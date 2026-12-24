//! Enregistrement des images : dans la bibliothèque Steam ou dans un dossier choisi.

use crate::{http, steamgriddb::Slot, Error, Result};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

/// Écart entre un SteamID64 et le numéro qui nomme le dossier du compte.
const STEAM_ID_BASE: u64 = 76_561_197_960_265_728;
const MAX_SIZE: usize = 150 * 1024 * 1024;
const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

fn storage(error: io::Error) -> Error {
    Error::Storage(error.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Png,
    Jpeg,
    Webp,
}

/// Image téléchargée dont le contenu a été reconnu.
#[derive(Debug)]
pub struct Artwork {
    bytes: Vec<u8>,
    format: Format,
}

impl Artwork {
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        let format = match bytes.as_slice() {
            [0x89, b'P', b'N', b'G', ..] => Format::Png,
            [0xff, 0xd8, 0xff, ..] => Format::Jpeg,
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Format::Webp,
            _ => return Err(Error::UnknownImage),
        };
        Ok(Self { bytes, format })
    }

    /// Télécharge une image de SteamGridDB, et d'aucun autre site.
    pub async fn download(url: &str) -> Result<Self> {
        let url = Url::parse(url).map_err(|_| Error::UnknownImage)?;
        let trusted = url.scheme() == "https"
            && url.host_str().is_some_and(|host| host.ends_with(".steamgriddb.com"));
        if !trusted {
            return Err(Error::UnknownImage);
        }
        Self::fetch(url).await
    }

    /// Sans contrôle du site : réservé aux tests et au développement.
    #[doc(hidden)]
    pub async fn fetch(url: Url) -> Result<Self> {
        // Une image animée peut être lourde : elle a plus de temps qu'une requête ordinaire.
        let request = http::client()?.get(url).timeout(Duration::from_secs(180));
        let mut response = request.send().await?;
        if !response.status().is_success() {
            return Err(Error::Status(response.status().as_u16()));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if bytes.len() + chunk.len() > MAX_SIZE {
                return Err(Error::UnknownImage);
            }
            bytes.extend_from_slice(&chunk);
        }
        Self::from_bytes(bytes)
    }

    /// Enregistre l'image sous un nom lisible, sans remplacer un fichier existant.
    pub fn save_to(&self, folder: &Path, game: &str, slot: Slot) -> Result<PathBuf> {
        let extension = match self.format {
            Format::Png => "png",
            Format::Jpeg => "jpg",
            Format::Webp => "webp",
        };
        let label = match slot {
            Slot::Portrait => "grid",
            Slot::Landscape => "grid horizontale",
            Slot::Hero => "hero",
        };
        let base = format!("{} - {label}", file_name(game));
        for number in 1.. {
            let suffix = if number == 1 { String::new() } else { format!(" ({number})") };
            let path = folder.join(format!("{base}{suffix}.{extension}"));
            match fs::File::create_new(&path) {
                Ok(mut file) => {
                    io::Write::write_all(&mut file, &self.bytes).map_err(storage)?;
                    return Ok(path);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(storage(error)),
            }
        }
        unreachable!()
    }
}

/// Retire ce que Windows refuse dans un nom de fichier.
fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c })
        .take(100)
        .collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    match clean.trim_end_matches(['.', ' ']) {
        "" => "Jeu".to_owned(),
        clean => clean.to_owned(),
    }
}

/// Image personnalisée présente dans la bibliothèque Steam.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CustomImage {
    pub app_id: u32,
    pub slot: Slot,
    pub path: PathBuf,
    /// Change quand le fichier est remplacé.
    pub modified: u64,
    /// Vrai si cette image vient de l'app et que la précédente peut être rétablie.
    pub restorable: bool,
}

/// Ce que l'app a remplacé pour un emplacement.
#[derive(Serialize, Deserialize)]
struct Backup {
    /// Empreinte de l'image posée par l'app.
    applied: String,
    /// Fichiers qui étaient là avant. Vide si Steam montrait son image d'origine.
    originals: Vec<String>,
}

const BACKUP_FILE: &str = "backup.json";

/// Images personnalisées d'un compte sur cet ordinateur.
pub struct SteamLibrary {
    grid: PathBuf,
    backups: PathBuf,
}

impl SteamLibrary {
    /// `backups` est le dossier où l'app garde les images remplacées.
    pub fn open(steam: &Path, steam_id: &str, backups: &Path) -> Result<Self> {
        let account = steam_id
            .parse::<u64>()
            .ok()
            .and_then(|id| id.checked_sub(STEAM_ID_BASE))
            .ok_or(Error::InvalidSteamId)?
            .to_string();
        let config = steam.join("userdata").join(&account).join("config");
        if !config.is_dir() {
            return Err(Error::AccountNotOnComputer);
        }
        Ok(Self { grid: config.join("grid"), backups: backups.join(account) })
    }

    pub fn folder(&self) -> &Path {
        &self.grid
    }

    fn stem(app_id: u32, slot: Slot) -> String {
        match slot {
            Slot::Portrait => format!("{app_id}p"),
            Slot::Landscape => app_id.to_string(),
            Slot::Hero => format!("{app_id}_hero"),
        }
    }

    /// Fichiers actuellement utilisés pour un emplacement.
    fn current(&self, app_id: u32, slot: Slot) -> Vec<String> {
        let stem = Self::stem(app_id, slot);
        EXTENSIONS
            .iter()
            .map(|extension| format!("{stem}.{extension}"))
            .filter(|name| self.grid.join(name).is_file())
            .collect()
    }

    fn backup_folder(&self, app_id: u32, slot: Slot) -> PathBuf {
        self.backups.join(Self::stem(app_id, slot))
    }

    /// La sauvegarde, seulement si l'image en place est toujours celle posée par l'app.
    fn backup(&self, app_id: u32, slot: Slot) -> Option<Backup> {
        let file = self.backup_folder(app_id, slot).join(BACKUP_FILE);
        let backup: Backup = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
        let current = self.current(app_id, slot);
        let [name] = current.as_slice() else { return None };
        let bytes = fs::read(self.grid.join(name)).ok()?;
        (fingerprint(&bytes) == backup.applied).then_some(backup)
    }

    /// Pose une image et garde celle qu'elle remplace.
    pub fn apply(&self, app_id: u32, slot: Slot, artwork: &Artwork) -> Result<()> {
        fs::create_dir_all(&self.grid).map_err(storage)?;
        let current = self.current(app_id, slot);
        let folder = self.backup_folder(app_id, slot);
        let originals = match self.backup(app_id, slot) {
            // L'app remplace sa propre image : la sauvegarde de départ reste la bonne.
            Some(backup) => backup.originals,
            None => {
                if folder.exists() {
                    fs::remove_dir_all(&folder).map_err(storage)?;
                }
                fs::create_dir_all(&folder).map_err(storage)?;
                for name in &current {
                    fs::copy(self.grid.join(name), folder.join(name)).map_err(storage)?;
                }
                current.clone()
            }
        };

        // Steam ne cherche que des .png et des .jpg, mais lit le WebP rangé sous un nom en .png.
        let extension = if artwork.format == Format::Jpeg { "jpg" } else { "png" };
        let stem = Self::stem(app_id, slot);
        let temporary = self.grid.join(format!("{stem}.steam-grid.tmp"));
        fs::write(&temporary, &artwork.bytes).map_err(storage)?;
        let backup = Backup { applied: fingerprint(&artwork.bytes), originals };
        let state = serde_json::to_vec(&backup).map_err(|e| Error::Storage(e.to_string()))?;
        fs::write(folder.join(BACKUP_FILE), state).map_err(storage)?;
        self.remove(&current)?;
        fs::rename(temporary, self.grid.join(format!("{stem}.{extension}"))).map_err(storage)
    }

    /// Remet l'image d'avant l'app. Renvoie faux s'il n'y a rien à rétablir.
    pub fn restore(&self, app_id: u32, slot: Slot) -> Result<bool> {
        let Some(backup) = self.backup(app_id, slot) else {
            return Ok(false);
        };
        let folder = self.backup_folder(app_id, slot);
        let applied = self.current(app_id, slot);
        for name in &backup.originals {
            fs::copy(folder.join(name), self.grid.join(name)).map_err(storage)?;
        }
        let leftover: Vec<_> =
            applied.into_iter().filter(|name| !backup.originals.contains(name)).collect();
        self.remove(&leftover)?;
        fs::remove_dir_all(folder).map_err(storage)?;
        Ok(true)
    }

    fn remove(&self, names: &[String]) -> Result<()> {
        names.iter().try_for_each(|name| fs::remove_file(self.grid.join(name)).map_err(storage))
    }

    pub fn custom_images(&self) -> Vec<CustomImage> {
        let Ok(entries) = fs::read_dir(&self.grid) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let extension = path.extension()?.to_str()?.to_ascii_lowercase();
                if !EXTENSIONS.contains(&extension.as_str()) {
                    return None;
                }
                let stem = path.file_stem()?.to_str()?;
                let (id, slot) = if let Some(id) = stem.strip_suffix("_hero") {
                    (id, Slot::Hero)
                } else if let Some(id) = stem.strip_suffix('p') {
                    (id, Slot::Portrait)
                } else {
                    (stem, Slot::Landscape)
                };
                let app_id = id.parse().ok()?;
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some(CustomImage {
                    app_id,
                    slot,
                    modified: modified.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64,
                    restorable: self.backup(app_id, slot).is_some(),
                    path,
                })
            })
            .collect()
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::serve;
    use std::sync::atomic::{AtomicU32, Ordering};

    const ID: &str = "76561197960265770"; // compte 42

    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            static COUNT: AtomicU32 = AtomicU32::new(0);
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("steam-grid-{}-{number}", std::process::id()));
            fs::create_dir_all(path.join("userdata/42/config")).unwrap();
            Self(path)
        }
        fn library(&self) -> SteamLibrary {
            SteamLibrary::open(&self.0, ID, &self.0.join("backups")).unwrap()
        }
        fn write(&self, name: &str, content: &[u8]) {
            let grid = self.0.join("userdata/42/config/grid");
            fs::create_dir_all(&grid).unwrap();
            fs::write(grid.join(name), content).unwrap();
        }
        /// Nom et contenu de chaque fichier du dossier grid.
        fn files(&self) -> Vec<(String, Vec<u8>)> {
            let mut files: Vec<_> = fs::read_dir(self.0.join("userdata/42/config/grid"))
                .unwrap()
                .map(|e| e.unwrap())
                .map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap()))
                .collect();
            files.sort();
            files
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn png(tag: u8) -> Artwork {
        Artwork::from_bytes(vec![0x89, b'P', b'N', b'G', tag]).unwrap()
    }

    fn file(name: &str, content: &[u8]) -> (String, Vec<u8>) {
        (name.to_owned(), content.to_vec())
    }

    #[test]
    fn apply_then_restore_brings_back_the_previous_image() {
        let folder = Folder::new();
        folder.write("620p.jpg", b"ancienne");
        folder.write("620.png", b"autre emplacement");
        folder.write("6200p.png", b"autre jeu");
        let before = folder.files();
        let library = folder.library();

        library.apply(620, Slot::Portrait, &png(1)).unwrap();
        library.apply(620, Slot::Portrait, &png(2)).unwrap();
        assert_eq!(
            folder.files(),
            [
                file("620.png", b"autre emplacement"),
                file("6200p.png", b"autre jeu"),
                file("620p.png", &png(2).bytes),
            ]
        );
        assert!(library.restore(620, Slot::Portrait).unwrap());
        assert_eq!(folder.files(), before);
        assert!(!library.restore(620, Slot::Portrait).unwrap());
    }

    #[test]
    fn restore_without_previous_image_returns_to_steam_artwork() {
        let folder = Folder::new();
        let library = folder.library();
        library.apply(620, Slot::Hero, &png(1)).unwrap();
        let images = library.custom_images();
        assert_eq!((images[0].app_id, images[0].slot), (620, Slot::Hero));
        assert!(images[0].restorable);
        assert!(library.restore(620, Slot::Hero).unwrap());
        assert!(folder.files().is_empty());
    }

    #[test]
    fn image_changed_outside_the_app_is_never_lost() {
        let folder = Folder::new();
        folder.write("620p.png", b"v1");
        let library = folder.library();
        library.apply(620, Slot::Portrait, &png(1)).unwrap();
        folder.write("620p.png", b"v2");
        assert!(!library.restore(620, Slot::Portrait).unwrap());
        library.apply(620, Slot::Portrait, &png(2)).unwrap();
        library.restore(620, Slot::Portrait).unwrap();
        assert_eq!(folder.files(), [file("620p.png", b"v2")]);
    }

    #[test]
    fn formats_use_names_steam_can_read() {
        let folder = Folder::new();
        let library = folder.library();
        let webp = Artwork::from_bytes(b"RIFF0000WEBPxx".to_vec()).unwrap();
        let jpeg = Artwork::from_bytes(vec![0xff, 0xd8, 0xff, 0]).unwrap();
        library.apply(5, Slot::Hero, &webp).unwrap();
        library.apply(5, Slot::Landscape, &jpeg).unwrap();
        let names: Vec<_> = folder.files().into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["5.jpg", "5_hero.png"]);
        assert!(matches!(Artwork::from_bytes(b"<html>".to_vec()), Err(Error::UnknownImage)));
    }

    #[test]
    fn account_must_exist_on_this_computer() {
        let folder = Folder::new();
        let open = |id| SteamLibrary::open(&folder.0, id, &folder.0).err().unwrap();
        assert!(matches!(open("76561197960265771"), Error::AccountNotOnComputer));
        assert!(matches!(open("12"), Error::InvalidSteamId));
    }

    #[test]
    fn saved_files_have_readable_names_and_replace_nothing() {
        let folder = Folder::new();
        let name = "Baldur's Gate 3: Édition / Test?.";
        let first = png(1).save_to(&folder.0, name, Slot::Hero).unwrap();
        let second = png(2).save_to(&folder.0, name, Slot::Hero).unwrap();
        assert_eq!(first.file_name().unwrap(), "Baldur's Gate 3 Édition Test - hero.png");
        assert_eq!(second.file_name().unwrap(), "Baldur's Gate 3 Édition Test - hero (2).png");
        assert_eq!(fs::read(first).unwrap(), png(1).bytes);
    }

    #[tokio::test]
    async fn only_steamgriddb_images_are_downloaded() {
        for url in [
            "http://cdn2.steamgriddb.com/a.png",
            "https://example.com/a.png",
            "https://steamgriddb.com.example.com/a.png",
            "file:///C:/a.png",
        ] {
            assert!(matches!(Artwork::download(url).await, Err(Error::UnknownImage)), "{url}");
        }
        let (url, _) = serve("200 OK", "pas une image");
        assert!(matches!(Artwork::fetch(url.parse().unwrap()).await, Err(Error::UnknownImage)));
    }
}
