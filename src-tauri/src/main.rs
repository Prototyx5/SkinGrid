#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod settings;

use serde::Serialize;
use settings::Settings;
use steam_core::{
    accounts::{self, Account},
    api::{Game, SteamApi},
    secrets::{self, Secret},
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

#[tauri::command(async)]
fn get_setup(app: AppHandle) -> Result<Setup> {
    Ok(Setup {
        steam_id: Settings::load(&app).steam_id,
        has_steam_key: secrets::load(Secret::Steam)?.is_some(),
        has_steamgriddb_key: secrets::load(Secret::SteamGridDb)?.is_some(),
        accounts: accounts::local_accounts(),
    })
}

/// Vérifie le compte et la clé auprès de Steam avant d'enregistrer quoi que ce soit.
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

    secrets::save(Secret::Steam, &steam_key)?;
    if !steamgriddb_key.trim().is_empty() {
        secrets::save(Secret::SteamGridDb, steamgriddb_key.trim())?;
    }
    Settings { steam_id: Some(steam_id) }.save(&app)?;
    Ok(games)
}

#[tauri::command]
async fn list_games(app: AppHandle) -> Result<Vec<Game>> {
    let key = secrets::load(Secret::Steam)?.ok_or(Error::MissingKey)?;
    let steam_id = Settings::load(&app).steam_id.ok_or(Error::InvalidSteamId)?;
    steam_api(&key)?.owned_games(&steam_id).await
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_setup, save_setup, list_games])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer l'application");
}
