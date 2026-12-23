#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod settings;

use serde::Serialize;
use settings::Settings;
use steam_core::{
    accounts::{self, Account},
    api::{Game, SteamApi, StoreImages},
    secrets::{self, Secret},
    steamgriddb::{Filters, ImagePage, Slot, SteamGridDb},
    Error, Result,
};
use tauri::AppHandle;

/// Les clés elles-mêmes ne sont jamais renvoyées à l'interface.
#[derive(Serialize)]
struct Setup {
    steam_id: Option<String>,
    has_steam_key: bool,
    has_steamgriddb_key: bool,
    accounts: Vec<Account>,
}

fn steam_api(key: &str) -> Result<SteamApi> {
    // Permet de tester avec un faux serveur, en développement seulement.
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("STEAM_GRID_API_URL") {
        return SteamApi::with_base_url(key, &url);
    }
    SteamApi::new(key)
}

fn saved_steam_api() -> Result<SteamApi> {
    steam_api(&secrets::load(Secret::Steam)?.ok_or(Error::MissingKey)?)
}

fn steamgriddb(key: &str) -> Result<SteamGridDb> {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("STEAM_GRID_IMAGES_URL") {
        return SteamGridDb::with_base_url(key, &url);
    }
    SteamGridDb::new(key)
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
    Ok(games)
}

#[tauri::command]
async fn list_games(app: AppHandle) -> Result<Vec<Game>> {
    let steam_id = Settings::load(&app).steam_id.ok_or(Error::InvalidSteamId)?;
    saved_steam_api()?.owned_games(&steam_id).await
}

#[tauri::command]
async fn store_images(app_ids: Vec<u32>) -> Result<Vec<StoreImages>> {
    saved_steam_api()?.store_images(&app_ids).await
}

#[tauri::command]
async fn list_images(app_id: u32, slot: Slot, filters: Filters, page: u32) -> Result<ImagePage> {
    let key = secrets::load(Secret::SteamGridDb)?.ok_or(Error::MissingGridKey)?;
    steamgriddb(&key)?.images(app_id, slot, filters, page).await
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_setup,
            save_setup,
            list_games,
            store_images,
            list_images
        ])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer l'application");
}
