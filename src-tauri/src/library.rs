//! Commandes qui écrivent les images : dans Steam ou dans un dossier.

use crate::settings::Settings;
use serde::Deserialize;
use std::path::PathBuf;
use steam_core::{
    accounts,
    artwork::{Artwork, CustomImage, SteamLibrary},
    steamgriddb::Slot,
    Error, Result,
};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

/// Image choisie dans l'interface pour un emplacement.
#[derive(Deserialize)]
pub struct Choice {
    slot: Slot,
    url: String,
}

impl Choice {
    async fn download(&self) -> Result<Artwork> {
        #[cfg(debug_assertions)]
        if std::env::var_os("STEAM_GRID_IMAGES_URL").is_some() {
            return Artwork::fetch(self.url.parse().map_err(|_| Error::UnknownImage)?).await;
        }
        Artwork::download(&self.url).await
    }
}

fn storage(error: impl ToString) -> Error {
    Error::Storage(error.to_string())
}

fn library(app: &AppHandle) -> Result<SteamLibrary> {
    let steam = accounts::steam_path().ok_or(Error::SteamNotFound)?;
    let steam_id = Settings::load(app).steam_id.ok_or(Error::InvalidSteamId)?;
    let backups = app.path().app_data_dir().map_err(storage)?.join("backups");
    let library = SteamLibrary::open(&steam, &steam_id, &backups)?;
    // Autorise l'interface à afficher les images de ce dossier, et de lui seul.
    app.asset_protocol_scope().allow_directory(library.folder(), false).map_err(storage)?;
    Ok(library)
}

/// Télécharge toutes les images avant d'en utiliser une, pour ne rien faire à moitié.
async fn download_all(choices: Vec<Choice>) -> Result<Vec<(Slot, Artwork)>> {
    let mut artworks = Vec::new();
    for choice in choices {
        artworks.push((choice.slot, choice.download().await?));
    }
    Ok(artworks)
}

#[tauri::command(async)]
pub fn custom_images(app: AppHandle) -> Result<Vec<CustomImage>> {
    Ok(library(&app)?.custom_images())
}

#[tauri::command]
pub async fn apply_images(app: AppHandle, app_id: u32, choices: Vec<Choice>) -> Result<()> {
    let library = library(&app)?;
    for (slot, artwork) in download_all(choices).await? {
        library.apply(app_id, slot, &artwork)?;
    }
    Ok(())
}

/// Remet les images que l'app avait remplacées pour ce jeu.
#[tauri::command(async)]
pub fn restore_images(app: AppHandle, app_id: u32) -> Result<()> {
    let library = library(&app)?;
    for slot in [Slot::Portrait, Slot::Landscape, Slot::Hero] {
        library.restore(app_id, slot)?;
    }
    Ok(())
}

/// Demande un dossier puis y enregistre les images. `None` si la personne annule.
#[tauri::command]
pub async fn save_images(
    app: AppHandle,
    game: String,
    choices: Vec<Choice>,
) -> Result<Option<PathBuf>> {
    let Some(folder) = pick_folder(&app)? else {
        return Ok(None);
    };
    for (slot, artwork) in download_all(choices).await? {
        artwork.save_to(&folder, &game, slot)?;
    }
    Ok(Some(folder))
}

fn pick_folder(app: &AppHandle) -> Result<Option<PathBuf>> {
    #[cfg(debug_assertions)]
    if let Some(folder) = std::env::var_os("STEAM_GRID_SAVE_DIR") {
        return Ok(Some(folder.into()));
    }
    let mut dialog = app.dialog().file().set_title("Choisir où enregistrer les images");
    if let Ok(folder) = app.path().download_dir() {
        dialog = dialog.set_directory(folder);
    }
    dialog.blocking_pick_folder().map(|folder| folder.into_path().map_err(storage)).transpose()
}
