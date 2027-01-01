//! Commandes qui lisent et écrivent les images : dans Steam ou dans un dossier.

use crate::{links::SavedFolder, settings::Settings};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};
use steam_core::{
    accounts,
    api::Game,
    artwork::{self, Artwork, CustomImage, Removal, SteamLibrary},
    client,
    icons::IconNames,
    steamgriddb::{Slot, Unrated},
    Error, Language, Result,
};
use tauri::{
    http::{
        header::{ACCESS_CONTROL_ALLOW_ORIGIN, CONTENT_TYPE},
        HeaderValue, Response, StatusCode,
    },
    ipc::{InvokeBody, Request},
    AppHandle, Manager, WebviewWindow,
};
use tauri_plugin_dialog::DialogExt;

/// Adresse sous laquelle l'interface affiche les images personnalisées.
pub const SCHEME: &str = "steam-image";

/// Une seule opération à la fois touche aux fichiers : sinon, une image en cours de
/// remplacement passerait pour une image perdue.
static FILES: Mutex<()> = Mutex::new(());

fn files() -> MutexGuard<'static, ()> {
    FILES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Image choisie dans l'interface pour un emplacement.
#[derive(Deserialize)]
pub struct Choice {
    slot: Slot,
    url: String,
    /// Numéro SteamGridDB. Absent pour une image de l'ordinateur.
    id: Option<u64>,
    /// Ce qu'en dit SteamGridDB, ou la personne pour une image de l'ordinateur. Absent si on ne sait pas.
    nsfw: Option<bool>,
}

/// Image de l'ordinateur prête à être placée.
#[derive(Serialize)]
pub struct Imported {
    number: usize,
    animated: bool,
    mime: &'static str,
}

/// Images choisies sur l'ordinateur depuis l'ouverture de l'app. Leur place est leur numéro.
#[derive(Default)]
pub struct Imports(Mutex<Vec<Arc<Artwork>>>);

/// Noms des icônes, notés chaque fois que Steam donne une liste de jeux.
#[derive(Default)]
pub struct KnownIcons(Mutex<IconNames>);

impl KnownIcons {
    pub fn add<'a>(&self, games: impl IntoIterator<Item = &'a Game>) {
        let mut names = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        names.extend(games.into_iter().map(|game| (game.app_id, game.icon.clone())));
    }

    fn names(&self) -> IconNames {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Début de l'adresse d'une image importée, suivi de son numéro.
const IMPORT: &str = "import:";

impl Imports {
    fn add(&self, artwork: Artwork) -> usize {
        let mut images = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        images.push(Arc::new(artwork));
        images.len() - 1
    }

    fn get(&self, number: &str) -> Option<Arc<Artwork>> {
        let images = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        images.get(number.parse::<usize>().ok()?).cloned()
    }
}

impl Choice {
    async fn artwork(&self, app: &AppHandle) -> Result<Arc<Artwork>> {
        match self.url.strip_prefix(IMPORT) {
            Some(number) => app.state::<Imports>().get(number).ok_or(Error::UnknownImage),
            None => self.download().await.map(Arc::new),
        }
    }

    async fn download(&self) -> Result<Artwork> {
        #[cfg(debug_assertions)]
        if std::env::var_os("STEAM_GRID_IMAGES_URL").is_some() {
            return Artwork::fetch(self.url.parse().map_err(|_| Error::UnknownImage)?).await;
        }
        Artwork::download(&self.url).await
    }
}

/// Emplacement d'un jeu.
#[derive(Serialize, Deserialize)]
pub struct Place {
    app_id: u32,
    slot: Slot,
}

/// Image de Steam à chercher sur SteamGridDB.
#[derive(Deserialize)]
pub struct Unchecked {
    app_id: u32,
    /// Numéro SteamGridDB, si l'app le connaît.
    image: Option<u64>,
}

#[derive(Serialize)]
pub struct CustomImages {
    folder: PathBuf,
    images: Vec<CustomImage>,
    /// Jeux dont Steam a remis l'icône d'origine.
    lost_icons: Vec<u32>,
}

fn storage(error: impl ToString) -> Error {
    Error::Storage(error.to_string())
}

pub fn library(app: &AppHandle) -> Result<SteamLibrary> {
    let steam = accounts::steam_path().ok_or(Error::SteamNotFound)?;
    let steam_id = Settings::load(app).steam_id.ok_or(Error::InvalidSteamId)?;
    let data = app.path().app_data_dir().map_err(storage)?;
    SteamLibrary::open(&steam, &steam_id, &data, app.state::<KnownIcons>().names())
}

/// Télécharge toutes les images avant d'en utiliser une, pour ne rien faire à moitié.
async fn download_all(app: &AppHandle, choices: Vec<Choice>) -> Result<Vec<(Choice, Arc<Artwork>)>> {
    let mut artworks = Vec::new();
    for choice in choices {
        let artwork = choice.artwork(app).await?;
        artworks.push((choice, artwork));
    }
    Ok(artworks)
}

/// Répond à une adresse de la forme `/620/hero`, ou `/import/0` pour une image importée.
pub fn serve(app: &AppHandle, path: &str) -> Response<Vec<u8>> {
    let image = || {
        let (app_id, slot) = path.trim_start_matches('/').split_once('/')?;
        if app_id == "import" {
            let artwork = app.state::<Imports>().get(slot)?;
            return Some((artwork.bytes().to_vec(), artwork.mime()));
        }
        let slot = match slot {
            "portrait" => Slot::Portrait,
            "landscape" => Slot::Landscape,
            "hero" => Slot::Hero,
            "logo" => Slot::Logo,
            "icon" => Slot::Icon,
            _ => return None,
        };
        library(app).ok()?.read(app_id.parse().ok()?, slot)
    };
    let mut response = Response::default();
    match image() {
        Some((bytes, mime)) => {
            let headers = response.headers_mut();
            headers.insert(CONTENT_TYPE, mime.parse().expect("type connu"));
            // Sans cela, l'interface pourrait montrer l'image mais pas la rogner.
            headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
            *response.body_mut() = bytes;
        }
        None => *response.status_mut() = StatusCode::NOT_FOUND,
    }
    response
}

#[tauri::command(async)]
pub fn custom_images(app: AppHandle) -> Result<CustomImages> {
    let library = library(&app)?;
    let _files = files();
    Ok(CustomImages {
        folder: library.folder().to_owned(),
        images: library.custom_images(),
        lost_icons: library.lost_icons(),
    })
}

/// Remet les icônes que Steam a remplacées par celles d'origine.
#[tauri::command(async)]
pub fn put_icons_back(app: AppHandle) -> Result<()> {
    let library = library(&app)?;
    let _files = files();
    library.put_icons_back()
}

/// Laisse à Steam les icônes qu'il a remises.
#[tauri::command(async)]
pub fn forget_lost_icons(app: AppHandle) -> Result<()> {
    let library = library(&app)?;
    let _files = files();
    library.forget_lost_icons()
}

/// Si la personne l'a demandé, garde une copie des images et remet celles que Steam a perdues.
#[tauri::command(async)]
pub fn keep_images(app: AppHandle) -> Result<Vec<Place>> {
    if !Settings::load(&app).keep_images {
        return Ok(Vec::new());
    }
    let library = library(&app)?;
    let _files = files();
    let put_back = library.keep()?;
    Ok(put_back.into_iter().map(|(app_id, slot)| Place { app_id, slot }).collect())
}

#[tauri::command(async)]
pub fn set_keep_images(app: AppHandle, keep: bool) -> Result<()> {
    let library = library(&app)?;
    let _files = files();
    if keep {
        library.keep()?;
    }
    let mut settings = Settings::load(&app);
    settings.keep_images = keep;
    settings.save(&app)?;
    // D'anciennes copies reviendraient par surprise si la personne réactivait l'option.
    if keep { Ok(()) } else { library.forget_all() }
}

/// Retire de Steam des images que l'app vient d'y remettre.
#[tauri::command(async)]
pub fn take_off_images(app: AppHandle, places: Vec<Place>) -> Result<()> {
    let library = library(&app)?;
    let _files = files();
    places.iter().try_for_each(|place| library.take_off(place.app_id, place.slot))
}

/// Efface les images retirées la dernière fois : l'annulation ne vaut que tant que l'app est ouverte.
pub fn purge_removed(app: &AppHandle) -> Result<()> {
    let _files = files();
    artwork::purge_removed(&app.path().app_data_dir().map_err(storage)?)
}

/// Retire des images de Steam, qui reprend celles d'origine.
#[tauri::command(async)]
pub fn remove_images(app: AppHandle, places: Vec<Place>) -> Result<Removal> {
    let library = library(&app)?;
    let _files = files();
    let places: Vec<_> = places.iter().map(|place| (place.app_id, place.slot)).collect();
    library.remove_images(&places)
}

/// Retire les images personnalisées de tous les jeux Steam.
#[tauri::command(async)]
pub fn reset_images(app: AppHandle) -> Result<Removal> {
    let library = library(&app)?;
    let _files = files();
    library.reset()
}

/// Remet dans Steam les images du dernier retrait.
#[tauri::command(async)]
pub fn undo_removal(app: AppHandle) -> Result<()> {
    let library = library(&app)?;
    let _files = files();
    library.undo_removal()
}

/// Relance Steam pour qu'il affiche les images changées.
#[tauri::command(async)]
pub fn restart_steam() -> Result<()> {
    client::restart()
}

#[tauri::command]
pub async fn apply_images(app: AppHandle, app_id: u32, choices: Vec<Choice>) -> Result<()> {
    let library = library(&app)?;
    let artworks = download_all(&app, choices).await?;
    let _files = files();
    artworks
        .iter()
        .try_for_each(|(choice, artwork)| library.apply(app_id, choice.slot, artwork, choice.id))?;
    let sizes = library.sizes();
    let rated: Vec<_> = artworks
        .iter()
        .filter_map(|(choice, _)| Some((app_id, choice.slot, *sizes.get(&(app_id, choice.slot))?, choice.nsfw?)))
        .collect();
    // Les images sont en place : si cette note se perd, elle sera redemandée à SteamGridDB.
    let _ = library.rate(&rated);
    Ok(())
}

/// Cherche sur SteamGridDB si ces images, toutes du même emplacement, sont NSFW, et s'en souvient.
/// Renvoie les jeux dont l'image est NSFW.
#[tauri::command]
pub async fn check_nsfw(app: AppHandle, slot: Slot, images: Vec<Unchecked>) -> Result<Vec<u32>> {
    let library = library(&app)?;
    let sizes = {
        let _files = files();
        library.sizes()
    };
    let unrated: Vec<_> = images
        .iter()
        .filter_map(|Unchecked { app_id, image }| {
            Some(Unrated { app_id: *app_id, image: *image, size: *sizes.get(&(*app_id, slot))? })
        })
        .collect();
    let rated = crate::saved_steamgriddb()?.rate(slot, &unrated).await?;
    let _files = files();
    library.rate(&rated.iter().map(|(image, nsfw)| (image.app_id, slot, image.size, *nsfw)).collect::<Vec<_>>())?;
    Ok(rated.iter().filter(|(_, nsfw)| *nsfw).map(|(image, _)| image.app_id).collect())
}

/// Remet les images que l'app avait remplacées pour ce jeu.
#[tauri::command(async)]
pub fn restore_images(app: AppHandle, app_id: u32) -> Result<()> {
    let library = library(&app)?;
    let _files = files();
    for slot in [Slot::Portrait, Slot::Landscape, Slot::Hero, Slot::Logo, Slot::Icon] {
        if library.restore(app_id, slot)? {
            library.forget(app_id, slot)?;
        }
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
    let language = Settings::language(&app);
    let Some(folder) = pick_folder(&app, language)? else {
        return Ok(None);
    };
    for (choice, artwork) in download_all(&app, choices).await? {
        artwork.save_to(&folder, &game, label(choice.slot, language))?;
    }
    app.state::<SavedFolder>().set(&folder);
    Ok(Some(folder))
}

/// Demande une image de l'ordinateur. `None` si la personne annule.
#[tauri::command]
pub async fn import_image(app: AppHandle, window: WebviewWindow) -> Result<Option<Imported>> {
    let Some(path) = pick_image(&app, &window)? else { return Ok(None) };
    let artwork = Artwork::open(&path)?;
    let (animated, mime) = (artwork.is_animated(), artwork.mime());
    Ok(Some(Imported { number: app.state::<Imports>().add(artwork), animated, mime }))
}

/// Garde une image que l'interface vient de rogner, envoyée telle quelle. Renvoie son numéro.
#[tauri::command(async)]
pub fn import_crop(app: AppHandle, request: Request<'_>) -> Result<usize> {
    let InvokeBody::Raw(bytes) = request.body() else { return Err(Error::UnknownImage) };
    Ok(app.state::<Imports>().add(Artwork::from_bytes(bytes.clone())?))
}

fn pick_image(app: &AppHandle, window: &WebviewWindow) -> Result<Option<PathBuf>> {
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("STEAM_GRID_IMPORT") {
        return Ok(Some(path.into()));
    }
    let title = match Settings::language(app) {
        Language::En => "Choose an image",
        Language::Fr => "Choisir une image",
    };
    let mut dialog = app
        .dialog()
        .file()
        // La fenêtre attend la réponse : le jeu affiché ne change pas pendant le choix.
        .set_parent(window)
        .set_title(title)
        .add_filter("PNG, JPEG, WebP", &["png", "apng", "jpg", "jpeg", "webp"]);
    if let Ok(folder) = app.path().picture_dir() {
        dialog = dialog.set_directory(folder);
    }
    dialog.blocking_pick_file().map(|file| file.into_path().map_err(storage)).transpose()
}

fn label(slot: Slot, language: Language) -> &'static str {
    match (slot, language) {
        (Slot::Portrait, Language::En) => "cover",
        (Slot::Portrait, Language::Fr) => "jaquette",
        (Slot::Landscape, Language::En) => "wide cover",
        (Slot::Landscape, Language::Fr) => "jaquette large",
        (Slot::Hero, Language::En) => "banner",
        (Slot::Hero, Language::Fr) => "bannière",
        (Slot::Logo, _) => "logo",
        (Slot::Icon, Language::En) => "icon",
        (Slot::Icon, Language::Fr) => "icône",
    }
}

fn pick_folder(app: &AppHandle, language: Language) -> Result<Option<PathBuf>> {
    #[cfg(debug_assertions)]
    if let Some(folder) = std::env::var_os("STEAM_GRID_SAVE_DIR") {
        return Ok(Some(folder.into()));
    }
    let title = match language {
        Language::En => "Choose where to save the images",
        Language::Fr => "Choisir où enregistrer les images",
    };
    let mut dialog = app.dialog().file().set_title(title);
    if let Ok(folder) = app.path().download_dir() {
        dialog = dialog.set_directory(folder);
    }
    dialog.blocking_pick_folder().map(|folder| folder.into_path().map_err(storage)).transpose()
}
