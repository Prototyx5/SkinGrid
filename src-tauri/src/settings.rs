use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use steam_core::{Error, Language, Result};
use tauri::{AppHandle, Manager};

/// Réglages non secrets, enregistrés dans un fichier JSON.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub steam_id: Option<String>,
    /// La personne s'est connectée à Steam pour voir les jeux de sa famille.
    pub family_connected: bool,
    /// Vide tant que la personne n'a pas choisi : l'app le lui demande au lancement.
    pub language: Option<Language>,
    /// Garder une copie des images personnalisées et remettre celles que Steam perd.
    pub keep_images: bool,
}

fn storage(error: impl ToString) -> Error {
    Error::Storage(error.to_string())
}

fn path(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_config_dir().map_err(storage)?.join("settings.json"))
}

impl Settings {
    /// Un fichier absent ou illisible donne les réglages par défaut.
    pub fn load(app: &AppHandle) -> Self {
        path(app)
            .ok()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn language(app: &AppHandle) -> Language {
        Self::load(app).language.unwrap_or_default()
    }

    pub fn save(&self, app: &AppHandle) -> Result<()> {
        let path = path(app)?;
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(storage)?;
        }
        fs::write(path, serde_json::to_vec_pretty(self).map_err(storage)?).map_err(storage)
    }
}
