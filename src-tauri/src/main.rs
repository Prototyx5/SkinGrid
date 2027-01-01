#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod library;
mod links;
mod session;
mod settings;
mod update;

use serde::Serialize;
use settings::Settings;
use steam_core::{
    accounts::{self, Account},
    api::{self, Game, SteamApi, StoreImages},
    family::{self, FamilyGame},
    secrets::{self, Secret},
    steamgriddb::{Filters, ImagePage, Slot, SteamGridDb, Style},
    Error, Language, Result,
};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager, State, Window, WindowEvent};

/// Les clés elles-mêmes ne sont jamais renvoyées à l'interface.
#[derive(Serialize)]
struct Setup {
    steam_id: Option<String>,
    has_steam_key: bool,
    has_steamgriddb_key: bool,
    accounts: Vec<Account>,
}

fn steam_api(key: &str) -> Result<SteamApi> {
    SteamApi::with_base_url(key, &api_url())
}

fn api_url() -> String {
    // Permet de tester avec un faux serveur, en développement seulement.
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("STEAM_GRID_API_URL") {
        return url;
    }
    api::BASE_URL.to_owned()
}

fn saved_steam_api(app: &AppHandle) -> Result<SteamApi> {
    let key = secrets::load(Secret::Steam)?.ok_or(Error::MissingKey)?;
    Ok(steam_api(&key)?.with_language(Settings::language(app)))
}

fn steamgriddb(key: &str) -> Result<SteamGridDb> {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("STEAM_GRID_IMAGES_URL") {
        return SteamGridDb::with_base_url(key, &url);
    }
    SteamGridDb::new(key)
}

fn saved_steamgriddb() -> Result<SteamGridDb> {
    steamgriddb(&secrets::load(Secret::SteamGridDb)?.ok_or(Error::MissingGridKey)?)
}

/// Séparées des clés : elles se lisent même si le coffre de Windows ne répond pas.
#[derive(Serialize)]
struct Preferences {
    language: Option<Language>,
    keep_images: bool,
}

#[tauri::command(async)]
fn get_preferences(app: AppHandle) -> Preferences {
    let settings = Settings::load(&app);
    Preferences { language: settings.language, keep_images: settings.keep_images }
}

#[tauri::command(async)]
fn set_language(app: AppHandle, language: Language) -> Result<()> {
    let mut settings = Settings::load(&app);
    settings.language = Some(language);
    settings.save(&app)
}

#[tauri::command(async)]
fn get_setup(app: AppHandle) -> Result<Setup> {
    Ok(Setup {
        steam_id: Settings::load(&app).steam_id,
        has_steam_key: secrets::load(Secret::Steam)?.is_some(),
        has_steamgriddb_key: secrets::load(Secret::SteamGridDb)?.is_some(),
        accounts: accounts::local_accounts(),
    })
}

/// Vérifie le compte et les clés auprès des deux services avant d'enregistrer quoi que ce soit.
/// Un champ de clé laissé vide conserve la clé déjà enregistrée.
#[tauri::command]
async fn save_setup(
    app: AppHandle,
    profile: String,
    steam_key: String,
    steamgriddb_key: String,
) -> Result<Vec<Game>> {
    let steam_key = match steam_key.trim() {
        "" => secrets::load(Secret::Steam)?.ok_or(Error::MissingKey)?,
        key => key.to_owned(),
    };
    let api = steam_api(&steam_key)?;
    let steam_id = api.resolve_steam_id(&profile).await?;
    let games = api.owned_games(&steam_id).await?;
    let steamgriddb_key = steamgriddb_key.trim();
    if !steamgriddb_key.is_empty() {
        steamgriddb(steamgriddb_key)?.check_key().await?;
    }

    secrets::save(Secret::Steam, &steam_key)?;
    if !steamgriddb_key.is_empty() {
        secrets::save(Secret::SteamGridDb, steamgriddb_key)?;
    }
    let mut settings = Settings::load(&app);
    settings.steam_id = Some(steam_id);
    settings.save(&app)?;
    app.state::<library::KnownIcons>().add(&games);
    Ok(games)
}

#[tauri::command]
async fn list_games(app: AppHandle) -> Result<Vec<Game>> {
    let steam_id = Settings::load(&app).steam_id.ok_or(Error::InvalidSteamId)?;
    let games = saved_steam_api(&app)?.owned_games(&steam_id).await?;
    app.state::<library::KnownIcons>().add(&games);
    Ok(games)
}

#[tauri::command]
async fn store_images(app: AppHandle, app_ids: Vec<u32>) -> Result<Vec<StoreImages>> {
    saved_steam_api(&app)?.store_images(&app_ids).await
}

/// Jeux partagés par la famille. Sans `interactive`, aucune fenêtre ne s'affiche :
/// l'erreur `login_required` demande alors à l'interface de proposer la connexion.
#[tauri::command]
async fn list_family(app: AppHandle, interactive: bool) -> Result<Vec<FamilyGame>> {
    let mut settings = Settings::load(&app);
    if !interactive && !settings.family_connected {
        return Err(Error::LoginRequired);
    }
    let session = session::get(&app, interactive).await?;
    if settings.steam_id.as_ref() != Some(&session.steam_id) {
        family_log_out(app).await?;
        return Err(Error::WrongAccount);
    }
    if !settings.family_connected {
        settings.family_connected = true;
        settings.save(&app)?;
    }
    let api = SteamApi::with_access_token(session.access_token(), &api_url())?
        .with_language(Settings::language(&app));
    let games = family::shared_games(&api, &session.steam_id).await;
    if let Ok(games) = &games {
        app.state::<library::KnownIcons>().add(games.iter().map(|shared| &shared.game));
    }
    if matches!(games, Err(Error::LoginRequired)) {
        // La session vient d'être vérifiée : redemander une connexion n'y changerait rien.
        session::forget(&app);
        return Err(Error::FamilyRefused);
    }
    games
}

#[tauri::command]
async fn family_log_out(app: AppHandle) -> Result<()> {
    session::log_out(&app).await?;
    let mut settings = Settings::load(&app);
    settings.family_connected = false;
    settings.save(&app)
}

#[tauri::command]
async fn games_with_images(app_ids: Vec<u32>, filters: Filters) -> Result<Vec<u32>> {
    saved_steamgriddb()?.games_with_images(&app_ids, filters).await
}

#[tauri::command]
async fn list_images(
    app_id: u32,
    slot: Slot,
    filters: Filters,
    styles: Vec<Style>,
    page: u32,
) -> Result<ImagePage> {
    saved_steamgriddb()?.images(app_id, slot, filters, &styles, page).await
}

/// Vrai tant que fermer la fenêtre ferait perdre quelque chose. L'interface le tient à jour.
#[derive(Default)]
struct Unsaved(AtomicBool);

#[tauri::command]
fn set_unsaved(state: State<Unsaved>, unsaved: bool) {
    state.0.store(unsaved, Ordering::Relaxed);
}

/// La personne a confirmé : la fenêtre se ferme sans repasser par `ask_before_closing`.
#[tauri::command]
fn quit(window: Window) {
    let _ = window.destroy();
}

/// Sans rien à perdre, la fenêtre se ferme normalement, même si l'interface ne répond plus.
fn ask_before_closing(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else { return };
    if window.label() != "main" || !window.state::<Unsaved>().0.load(Ordering::Relaxed) {
        return;
    }
    api.prevent_close();
    // Fermée depuis la barre des tâches, la fenêtre peut être réduite : la question doit se voir.
    let _ = window.unminimize();
    let _ = window.set_focus();
    let _ = window.emit("close-asked", ());
}

fn main() {
    let context = tauri::generate_context!();
    if update::install_prepared(&context.package_info().version.to_string()) {
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(session::Session::default())
        .manage(links::SavedFolder::default())
        .manage(library::Imports::default())
        .manage(library::KnownIcons::default())
        .manage(Unsaved::default())
        .manage(update::Updater::default())
        .on_window_event(ask_before_closing)
        .setup(|app| {
            let app = app.handle().clone();
            // Sans gravité en cas d'échec : le prochain retrait efface aussi ces images.
            tauri::async_runtime::spawn_blocking(move || library::purge_removed(&app));
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol(library::SCHEME, |context, request, responder| {
            let app = context.app_handle().clone();
            // Lire le fichier ici bloquerait la fenêtre.
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(library::serve(&app, request.uri().path()));
            });
        })
        .invoke_handler(tauri::generate_handler![
            get_preferences,
            set_unsaved,
            quit,
            set_language,
            get_setup,
            save_setup,
            list_games,
            store_images,
            list_images,
            games_with_images,
            list_family,
            family_log_out,
            library::import_image,
            library::import_crop,
            library::custom_images,
            library::keep_images,
            library::put_icons_back,
            library::forget_lost_icons,
            library::set_keep_images,
            library::take_off_images,
            library::remove_images,
            library::reset_images,
            library::undo_removal,
            library::restart_steam,
            library::apply_images,
            library::check_nsfw,
            library::restore_images,
            library::save_images,
            update::check_update,
            update::download_update,
            update::cancel_update,
            update::install_update,
            update::update_outcome,
            links::open_link,
            links::open_steam_folder,
            links::open_saved_folder
        ])
        .build(context)
        .expect("the app could not start")
        .run(update::on_run_event);
}
