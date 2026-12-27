//! Ouverture des adresses et des dossiers cités dans l'interface.

use crate::library;
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};
use steam_core::{update::RELEASES_URL, Error, Result};
use tauri::{AppHandle, State};

/// Seuls sites que l'app ouvre dans le navigateur.
const SITES: [&str; 3] =
    ["https://steamcommunity.com/", "https://www.steamgriddb.com/", RELEASES_URL];

/// Dossier du dernier téléchargement.
#[derive(Default)]
pub struct SavedFolder(Mutex<Option<PathBuf>>);

impl SavedFolder {
    pub fn set(&self, folder: &Path) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(folder.to_owned());
    }
}

fn storage(error: impl ToString) -> Error {
    Error::Storage(error.to_string())
}

/// Ouvre une page dans le navigateur de la personne.
#[tauri::command(async)]
pub fn open_link(url: String) -> Result<()> {
    if !SITES.iter().any(|site| url.starts_with(site)) {
        return Err(Error::BadResponse);
    }
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(storage)
}

fn open_folder(folder: &Path) -> Result<()> {
    tauri_plugin_opener::open_path(folder, None::<&str>).map_err(storage)
}

// L'interface ne donne jamais le chemin : elle ne peut ouvrir que ces deux dossiers.

#[tauri::command(async)]
pub fn open_steam_folder(app: AppHandle) -> Result<()> {
    open_folder(library::library(&app)?.folder())
}

#[tauri::command(async)]
pub fn open_saved_folder(saved: State<SavedFolder>) -> Result<()> {
    let folder = saved.0.lock().unwrap_or_else(PoisonError::into_inner).clone();
    folder.map_or(Ok(()), |folder| open_folder(&folder))
}
