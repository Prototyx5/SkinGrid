//! Commandes qui annoncent une nouvelle version de l'app.

use steam_core::{
    update::{self, Update},
    Error, Result,
};
use tauri::AppHandle;

fn api_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("STEAM_GRID_UPDATE_URL") {
        return url;
    }
    update::API_URL.to_owned()
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<Update>> {
    update::newer_than(&app.package_info().version.to_string(), &api_url()).await
}

/// Ouvre la page d'une version dans le navigateur, et aucune autre adresse.
#[tauri::command(async)]
pub fn open_update(url: String) -> Result<()> {
    if !url.starts_with(update::RELEASES_URL) {
        return Err(Error::BadResponse);
    }
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| Error::Storage(e.to_string()))
}
