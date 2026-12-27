//! Commandes qui annoncent une nouvelle version de l'app.

use steam_core::{
    update::{self, Update},
    Result,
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
