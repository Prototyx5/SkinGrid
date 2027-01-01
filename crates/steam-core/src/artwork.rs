//! Enregistrement des images : dans la bibliothèque Steam ou dans un dossier choisi.

use crate::{
    http,
    icons::{self, IconNames, Icons},
    steamgriddb::Slot,
    Error, Result,
};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow,
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

/// Écart entre un SteamID64 et le numéro qui nomme le dossier du compte.
const STEAM_ID_BASE: u64 = 76_561_197_960_265_728;
const MAX_SIZE: usize = 150 * 1024 * 1024;
/// Steam numérote à partir d'ici les jeux ajoutés à la main, qui n'ont pas d'image d'origine.
const NON_STEAM: u32 = 1 << 31;
const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
/// Place que Steam donne au logo tant que personne n'en choisit une autre. Le retour à la ligne,
/// que Steam n'écrit pas, distingue ce fichier d'un réglage de la personne.
const LOGO_POSITION: &[u8] = b"{\"nVersion\":1,\"logoPosition\":{\"pinnedPosition\":\"BottomLeft\",\"nWidthPct\":50,\"nHeightPct\":50}}\n";

pub(crate) fn storage(error: io::Error) -> Error {
    Error::Storage(error.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Png,
    Jpeg,
    Webp,
    /// Icônes de SteamGridDB seulement.
    Ico,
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
            [0, 0, 1, 0, ..] => Format::Ico,
            _ => return Err(Error::UnknownImage),
        };
        Ok(Self { bytes, format })
    }

    /// Lit une image choisie sur l'ordinateur.
    pub fn open(path: &Path) -> Result<Self> {
        // Une erreur de lecture n'est pas un problème d'enregistrement.
        let size = fs::metadata(path).map_err(|_| Error::UnknownImage)?.len();
        if size > MAX_SIZE as u64 {
            return Err(Error::UnknownImage);
        }
        let artwork = Self::from_bytes(fs::read(path).map_err(|_| Error::UnknownImage)?)?;
        if artwork.format == Format::Ico { Err(Error::UnknownImage) } else { Ok(artwork) }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn mime(&self) -> &'static str {
        match self.format {
            Format::Png => "image/png",
            Format::Jpeg => "image/jpeg",
            Format::Webp => "image/webp",
            Format::Ico => "image/x-icon",
        }
    }

    /// Contenu que Steam sait afficher. Il ne lit pas le format ICO, même sous un autre nom :
    /// la plus grande image d'un tel fichier devient un PNG.
    pub(crate) fn for_steam(&self) -> Result<Cow<'_, [u8]>> {
        if self.format != Format::Ico {
            return Ok(Cow::Borrowed(&self.bytes));
        }
        let file = ico::IconDir::read(io::Cursor::new(&self.bytes)).map_err(|_| Error::UnknownImage)?;
        let mut entries: Vec<_> = file.entries().iter().collect();
        entries.sort_by_key(|entry| Reverse((entry.width() * entry.height(), entry.bits_per_pixel())));
        // Une image abîmée n'empêche pas d'utiliser la suivante.
        let image = entries.iter().find_map(|entry| entry.decode().ok()).ok_or(Error::UnknownImage)?;
        let mut png = Vec::new();
        image.write_png(&mut png).map_err(|_| Error::UnknownImage)?;
        Ok(Cow::Owned(png))
    }

    /// Vrai si l'image bouge : la rogner la figerait.
    pub fn is_animated(&self) -> bool {
        match self.format {
            // Un PNG animé l'annonce avant ses données, par un bloc `acTL`.
            Format::Png => {
                let mut rest = self.bytes.get(8..).unwrap_or_default();
                while let [a, b, c, d, kind @ ..] = rest {
                    match kind.get(..4) {
                        Some(b"acTL") => return true,
                        Some(b"IDAT") | None => return false,
                        _ => {}
                    }
                    let length = u32::from_be_bytes([*a, *b, *c, *d]) as usize;
                    // Longueur, nom, données puis somme de contrôle.
                    rest = rest.get(length.saturating_add(12)..).unwrap_or_default();
                }
                false
            }
            Format::Webp => {
                self.bytes.get(12..16) == Some(b"VP8X")
                    && self.bytes.get(20).is_some_and(|flags| flags & 0b10 != 0)
            }
            Format::Jpeg | Format::Ico => false,
        }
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
    /// `label` décrit l'image, par exemple « hero ».
    pub fn save_to(&self, folder: &Path, game: &str, label: &str) -> Result<PathBuf> {
        let extension = match self.format {
            Format::Png => "png",
            Format::Jpeg => "jpg",
            Format::Webp => "webp",
            Format::Ico => "ico",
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
        "" => "Steam".to_owned(),
        clean => clean.to_owned(),
    }
}

/// Image personnalisée présente dans la bibliothèque Steam.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CustomImage {
    pub app_id: u32,
    pub slot: Slot,
    /// Change quand le fichier est remplacé.
    pub modified: u64,
    /// Vrai si cette image vient de l'app et que la précédente peut être rétablie.
    pub restorable: bool,
    /// Vrai si l'app a remplacé une autre image personnalisée, qu'elle peut remettre.
    pub had_previous: bool,
    /// Numéro SteamGridDB de l'image, si l'app la connaît.
    pub image: Option<u64>,
    /// Jeu ajouté à la main dans Steam : sans cette image, il n'en aurait aucune.
    pub non_steam: bool,
    /// SteamGridDB dit cette image NSFW. `None` si l'app ne l'a pas encore cherché.
    pub nsfw: Option<bool>,
}

/// Résultat d'un retrait d'images.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Removal {
    pub removed: usize,
    /// Images restées en place, par exemple parce qu'un autre programme les utilise.
    pub failed: usize,
}

/// Ce que l'app a remplacé pour un emplacement.
#[derive(Serialize, Deserialize)]
struct Backup {
    /// Empreinte de l'image posée par l'app.
    applied: String,
    /// Fichiers qui étaient là avant. Vide si Steam montrait son image d'origine.
    originals: Vec<String>,
    /// Numéro SteamGridDB de l'image posée. Absent si elle vient de l'ordinateur, ou d'une version
    /// de l'app qui ne le notait pas.
    #[serde(default)]
    image: Option<u64>,
}

/// Ce que SteamGridDB dit d'une image. Sa taille montre si le fichier a été remplacé depuis :
/// contrairement à la date, elle ne change pas quand l'app remet l'image après un retrait.
#[derive(Serialize, Deserialize)]
struct Rating {
    size: u64,
    nsfw: bool,
}

const BACKUP_FILE: &str = "backup.json";
const KEPT_FILE: &str = "kept.json";

/// Fichier du dossier de Steam qui sert d'image à un emplacement.
#[derive(Debug, Clone)]
struct GridFile {
    name: String,
    /// Taille et date en millisecondes : elles changent quand le fichier est remplacé.
    stamp: (u64, u64),
}

/// Images personnalisées d'un compte sur cet ordinateur.
pub struct SteamLibrary {
    grid: PathBuf,
    backups: PathBuf,
    kept: PathBuf,
    removed: PathBuf,
    cache: PathBuf,
    ratings: PathBuf,
    icons: Icons,
}

/// Dossier où attendent les images retirées, tant que l'app est ouverte.
fn removed_folder(data: &Path) -> PathBuf {
    data.join("removed")
}

/// Efface pour de bon les images retirées pendant l'utilisation précédente de l'app.
pub fn purge_removed(data: &Path) -> Result<()> {
    remove_folder(&removed_folder(data))?;
    icons::purge_removed(data)
}

impl SteamLibrary {
    /// `data` est le dossier où l'app garde ses copies d'images.
    pub fn open(steam: &Path, steam_id: &str, data: &Path, icons: IconNames) -> Result<Self> {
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
        Ok(Self {
            grid: config.join("grid"),
            backups: data.join("backups").join(&account),
            kept: data.join("kept").join(&account),
            ratings: data.join("nsfw").join(format!("{account}.json")),
            removed: removed_folder(data).join(account),
            cache: steam.join("appcache").join("librarycache"),
            icons: Icons::open(steam, data, icons),
        })
    }

    pub fn folder(&self) -> &Path {
        &self.grid
    }

    fn stem(app_id: u32, slot: Slot) -> String {
        match slot {
            Slot::Portrait => format!("{app_id}p"),
            Slot::Landscape => app_id.to_string(),
            Slot::Hero => format!("{app_id}_hero"),
            Slot::Logo => format!("{app_id}_logo"),
            Slot::Icon => format!("{app_id}_icon"),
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
    /// `image` est son numéro SteamGridDB, pour la reconnaître plus tard.
    pub fn apply(
        &self,
        app_id: u32,
        slot: Slot,
        artwork: &Artwork,
        image: Option<u64>,
    ) -> Result<()> {
        if slot == Slot::Icon {
            return self.icons.apply(app_id, artwork, image);
        }
        if artwork.format == Format::Ico {
            return Err(Error::UnknownImage);
        }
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
        let backup = Backup { applied: fingerprint(&artwork.bytes), originals, image };
        let state = serde_json::to_vec(&backup).map_err(|e| Error::Storage(e.to_string()))?;
        fs::write(folder.join(BACKUP_FILE), state).map_err(storage)?;
        self.remove(&current)?;
        fs::rename(temporary, self.grid.join(format!("{stem}.{extension}"))).map_err(storage)?;
        self.place_logo(app_id, slot)
    }

    /// Steam n'affiche pas un logo dont il ignore la place, ce qui arrive aux jeux sans logo officiel.
    /// La place par défaut est alors écrite, puis effacée avec le logo.
    fn place_logo(&self, app_id: u32, slot: Slot) -> Result<()> {
        if slot != Slot::Logo {
            return Ok(());
        }
        let position = self.grid.join(format!("{app_id}.json"));
        if self.current(app_id, slot).is_empty() {
            if fs::read(&position).is_ok_and(|content| content == LOGO_POSITION) {
                fs::remove_file(position).map_err(storage)?;
            }
        } else if !position.exists() && !self.has_official_logo(app_id) {
            fs::write(position, LOGO_POSITION).map_err(storage)?;
        }
        Ok(())
    }

    /// Steam range le logo officiel dans le dossier du jeu, ou dans un de ses sous-dossiers.
    fn has_official_logo(&self, app_id: u32) -> bool {
        let folder = self.cache.join(app_id.to_string());
        let inside = names(&folder).into_iter().map(|name| folder.join(name));
        std::iter::once(folder.clone()).chain(inside).any(|folder| folder.join("logo.png").is_file())
    }

    /// Remet l'image d'avant l'app. Renvoie faux s'il n'y a rien à rétablir.
    pub fn restore(&self, app_id: u32, slot: Slot) -> Result<bool> {
        if slot == Slot::Icon {
            return self.icons.restore(app_id);
        }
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
        self.place_logo(app_id, slot)?;
        Ok(true)
    }

    fn remove(&self, names: &[String]) -> Result<()> {
        names.iter().try_for_each(|name| fs::remove_file(self.grid.join(name)).map_err(storage))
    }

    /// Images que Steam utilise, quel que soit l'outil qui les a posées.
    fn files(&self) -> BTreeMap<(u32, Slot), GridFile> {
        let mut files = BTreeMap::<_, GridFile>::new();
        for entry in fs::read_dir(&self.grid).into_iter().flatten().flatten() {
            let Ok(name) = entry.file_name().into_string() else { continue };
            let Some(key) = parse_name(&name) else { continue };
            // `metadata` suit les liens, contrairement à celle de `entry`.
            let Ok(data) = fs::metadata(entry.path()) else { continue };
            if !data.is_file() {
                continue;
            }
            let file = GridFile { name, stamp: stamp(&data) };
            // Un ancien fichier d'une autre extension peut rester : le plus récent compte.
            if files.get(&key).is_none_or(|known| known.stamp.1 < file.stamp.1) {
                files.insert(key, file);
            }
        }
        files
    }

    fn ratings(&self) -> BTreeMap<String, Rating> {
        fs::read(&self.ratings)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Note, pour des images de ces tailles, si SteamGridDB les dit NSFW.
    pub fn rate(&self, rated: &[(u32, Slot, u64, bool)]) -> Result<()> {
        let mut ratings = self.ratings();
        for &(app_id, slot, size, nsfw) in rated {
            ratings.insert(Self::stem(app_id, slot), Rating { size, nsfw });
        }
        let state = serde_json::to_vec(&ratings).map_err(|e| Error::Storage(e.to_string()))?;
        if let Some(folder) = self.ratings.parent() {
            fs::create_dir_all(folder).map_err(storage)?;
        }
        fs::write(&self.ratings, state).map_err(storage)
    }

    /// Taille de chaque image personnalisée en place.
    pub fn sizes(&self) -> BTreeMap<(u32, Slot), u64> {
        let icons = self.icons.list().into_iter().map(|icon| ((icon.app_id, Slot::Icon), icon.size));
        self.files().into_iter().map(|(place, file)| (place, file.stamp.0)).chain(icons).collect()
    }

    pub fn custom_images(&self) -> Vec<CustomImage> {
        let ratings = self.ratings();
        let nsfw = |app_id, slot, size| {
            ratings.get(&Self::stem(app_id, slot)).filter(|rating| rating.size == size).map(|rating| rating.nsfw)
        };
        let icons = self.icons.list().into_iter().map(|icon| CustomImage {
            app_id: icon.app_id,
            slot: Slot::Icon,
            modified: icon.modified,
            restorable: true,
            had_previous: false,
            image: icon.image,
            non_steam: false,
            nsfw: nsfw(icon.app_id, Slot::Icon, icon.size),
        });
        self.files()
            .into_iter()
            .map(|((app_id, slot), file)| {
                let backup = self.backup(app_id, slot);
                CustomImage {
                    app_id,
                    slot,
                    modified: file.stamp.1,
                    restorable: backup.is_some(),
                    image: backup.as_ref().and_then(|backup| backup.image),
                    had_previous: backup.is_some_and(|backup| !backup.originals.is_empty()),
                    non_steam: app_id >= NON_STEAM,
                    nsfw: nsfw(app_id, slot, file.stamp.0),
                }
            })
            .chain(icons)
            .collect()
    }

    /// Contenu et type de l'image personnalisée d'un emplacement.
    pub fn read(&self, app_id: u32, slot: Slot) -> Option<(Vec<u8>, &'static str)> {
        if slot == Slot::Icon {
            let icon = self.icons.read(app_id)?;
            let mime = icon.mime();
            return Some((icon.bytes, mime));
        }
        let newest = self
            .current(app_id, slot)
            .into_iter()
            .map(|name| self.grid.join(name))
            .max_by_key(|path| fs::metadata(path).map_or(0, |data| stamp(&data).1))?;
        let artwork = Artwork::from_bytes(fs::read(newest).ok()?).ok()?;
        let mime = artwork.mime();
        Some((artwork.bytes, mime))
    }

    /// Garde une copie des images personnalisées et remet celles que Steam a perdues.
    /// Une image changée ailleurs n'est jamais remplacée : c'est sa copie qui est mise à jour.
    /// Renvoie les emplacements remis en place.
    pub fn keep(&self) -> Result<Vec<(u32, Slot)>> {
        fs::create_dir_all(&self.kept).map_err(storage)?;
        let mut kept = self.kept_files();
        let files = self.files();

        for file in files.values() {
            if kept.get(&file.name) == Some(&file.stamp) && self.kept.join(&file.name).is_file() {
                continue;
            }
            copy(&self.grid.join(&file.name), &self.kept.join(&file.name))?;
            kept.insert(file.name.clone(), file.stamp);
        }

        let mut put_back = Vec::new();
        for name in kept.keys().cloned().collect::<Vec<_>>() {
            let key = parse_name(&name);
            let copied = self.kept.join(&name);
            match key.map(|key| (key, files.get(&key))) {
                // L'emplacement est vide dans Steam : l'image y retourne.
                Some((key, None)) if copied.is_file() => {
                    fs::create_dir_all(&self.grid).map_err(storage)?;
                    let target = self.grid.join(&name);
                    copy(&copied, &target)?;
                    kept.insert(name, stamp(&fs::metadata(target).map_err(storage)?));
                    self.place_logo(key.0, key.1)?;
                    put_back.push(key);
                }
                Some((_, Some(file))) if file.name == name => {}
                // Copie d'une image remplacée par un fichier d'une autre extension.
                _ => {
                    let _ = fs::remove_file(copied);
                    kept.remove(&name);
                }
            }
        }
        self.write_kept(&kept)?;
        put_back.extend(self.icons.put_back()?.into_iter().map(|app_id| (app_id, Slot::Icon)));
        put_back.sort();
        Ok(put_back)
    }

    /// Oublie la copie d'un emplacement, pour ne pas la remettre dans Steam.
    pub fn forget(&self, app_id: u32, slot: Slot) -> Result<()> {
        let mut kept = self.kept_files();
        let names: Vec<_> =
            kept.keys().filter(|name| parse_name(name) == Some((app_id, slot))).cloned().collect();
        for name in &names {
            let _ = fs::remove_file(self.kept.join(name));
            kept.remove(name);
        }
        if names.is_empty() { Ok(()) } else { self.write_kept(&kept) }
    }

    /// Retire de Steam une image que l'app y a remise, et n'y revient plus.
    pub fn take_off(&self, app_id: u32, slot: Slot) -> Result<()> {
        if slot == Slot::Icon {
            return self.icons.restore(app_id).map(drop);
        }
        self.forget(app_id, slot)?;
        self.remove(&self.current(app_id, slot))?;
        self.place_logo(app_id, slot)
    }

    /// Jeux dont Steam a remis l'icône d'origine.
    pub fn lost_icons(&self) -> Vec<u32> {
        self.icons.lost()
    }

    pub fn put_icons_back(&self) -> Result<()> {
        self.icons.put_back().map(drop)
    }

    /// Laisse à Steam les icônes qu'il a remises.
    pub fn forget_lost_icons(&self) -> Result<()> {
        self.icons.forget_lost()
    }

    /// Efface toutes les copies gardées. Les images de Steam ne changent pas.
    pub fn forget_all(&self) -> Result<()> {
        remove_folder(&self.kept)
    }

    /// Retire des images de Steam, quel que soit l'outil qui les a posées : le jeu reprend
    /// celles d'origine. Elles sont mises de côté pour `undo_removal`, jusqu'au retrait suivant.
    pub fn remove_images(&self, places: &[(u32, Slot)]) -> Result<Removal> {
        self.remove_where(|place| places.contains(&place))
    }

    /// Retire les images de tous les jeux Steam, sauf ceux ajoutés à la main.
    pub fn reset(&self) -> Result<Removal> {
        self.remove_where(|(app_id, _)| app_id < NON_STEAM)
    }

    fn remove_where(&self, wanted: impl Fn((u32, Slot)) -> bool) -> Result<Removal> {
        // Les copies gardées partent d'abord : sinon, l'app remettrait ces images dans Steam.
        let mut kept = self.kept_files();
        let forgotten: Vec<_> =
            kept.keys().filter(|name| parse_name(name).is_some_and(&wanted)).cloned().collect();
        for name in &forgotten {
            let _ = fs::remove_file(self.kept.join(name));
            kept.remove(name);
        }
        if !forgotten.is_empty() {
            self.write_kept(&kept)?;
        }

        remove_folder(&self.removed)?;
        fs::create_dir_all(&self.removed).map_err(storage)?;
        let mut places = BTreeMap::<_, bool>::new();
        for name in names(&self.grid) {
            let Some(place) = parse_name(&name).filter(|place| wanted(*place)) else { continue };
            let moved = move_file(&self.grid.join(&name), &self.removed.join(&name)).is_ok();
            // Un emplacement peut avoir plusieurs fichiers : il compte pour une seule image.
            *places.entry(place).or_insert(true) &= moved;
        }
        for (app_id, slot) in places.keys() {
            // Sans logo, une place qui reste ne gêne pas.
            let _ = self.place_logo(*app_id, *slot);
        }
        self.icons.purge_removed()?;
        for icon in self.icons.list().iter().filter(|icon| wanted((icon.app_id, Slot::Icon))) {
            places.insert((icon.app_id, Slot::Icon), self.icons.remove(icon.app_id).is_ok());
        }
        let removed = places.values().filter(|moved| **moved).count();
        Ok(Removal { removed, failed: places.len() - removed })
    }

    /// Remet les images du dernier retrait, sauf là où une autre image a été posée depuis.
    pub fn undo_removal(&self) -> Result<()> {
        let taken = self.files();
        for name in names(&self.removed) {
            let Some(place) = parse_name(&name).filter(|place| !taken.contains_key(place)) else { continue };
            move_file(&self.removed.join(&name), &self.grid.join(&name)).map_err(storage)?;
            self.place_logo(place.0, place.1)?;
        }
        self.icons.undo_removal()?;
        remove_folder(&self.removed)
    }

    /// Images gardées et état du fichier de Steam au moment de la copie.
    fn kept_files(&self) -> HashMap<String, (u64, u64)> {
        fs::read(self.kept.join(KEPT_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn write_kept(&self, kept: &HashMap<String, (u64, u64)>) -> Result<()> {
        let state = serde_json::to_vec(kept).map_err(|e| Error::Storage(e.to_string()))?;
        fs::write(self.kept.join(KEPT_FILE), state).map_err(storage)
    }
}

fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|entry| entry.file_name().into_string().ok()).collect()
}

pub(crate) fn remove_folder(folder: &Path) -> Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(storage(error)),
        _ => Ok(()),
    }
}

/// Steam peut être sur un autre disque que les données de l'app : le fichier est alors copié.
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to)?;
    fs::remove_file(from).inspect_err(|_| {
        // L'image est restée dans Steam : la copie ne doit pas compter comme retirée.
        let _ = fs::remove_file(to);
    })
}

/// Reconnaît le jeu et l'emplacement dans un nom comme `620_hero.png`.
fn parse_name(name: &str) -> Option<(u32, Slot)> {
    let (stem, extension) = name.rsplit_once('.')?;
    if !EXTENSIONS.iter().any(|known| known.eq_ignore_ascii_case(extension)) {
        return None;
    }
    let (id, slot) = if let Some(id) = stem.strip_suffix("_hero") {
        (id, Slot::Hero)
    } else if let Some(id) = stem.strip_suffix("_logo") {
        (id, Slot::Logo)
    } else if let Some(id) = stem.strip_suffix('p') {
        (id, Slot::Portrait)
    } else {
        (stem, Slot::Landscape)
    };
    Some((id.parse().ok()?, slot))
}

pub(crate) fn stamp(data: &fs::Metadata) -> (u64, u64) {
    let modified = data.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    (data.len(), modified.map_or(0, |time| time.as_millis() as u64))
}

/// Copie en deux temps, pour ne jamais laisser une image à moitié écrite.
fn copy(from: &Path, to: &Path) -> Result<()> {
    let temporary = to.with_extension("steam-grid.tmp");
    fs::copy(from, &temporary).and_then(|_| fs::rename(&temporary, to)).map_err(storage)
}

pub(crate) fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::serve;
    use std::sync::atomic::{AtomicU32, Ordering};

    const ID: &str = "76561197960265770"; // compte 42

    const ICON: &str = "0123456789abcdef0123456789abcdef01234567";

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
            self.library_with(ICON)
        }
        /// `icon` est le nom que Steam donne en ce moment à l'icône du jeu 620.
        fn library_with(&self, icon: &str) -> SteamLibrary {
            let icons = IconNames::from([(620, icon.to_owned()), (440, "../../piege".to_owned())]);
            SteamLibrary::open(&self.0, ID, &self.0.join("data"), icons).unwrap()
        }
        fn icon(&self, name: &str) -> PathBuf {
            self.0.join(format!("appcache/librarycache/620/{name}.jpg"))
        }
        fn write_icon(&self, name: &str, content: &[u8]) {
            fs::create_dir_all(self.icon(name).parent().unwrap()).unwrap();
            fs::write(self.icon(name), content).unwrap();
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
    fn applied_image_keeps_its_number_until_it_is_replaced() {
        let folder = Folder::new();
        let library = folder.library();
        let number = || library.custom_images()[0].image;
        library.apply(620, Slot::Portrait, &png(1), Some(42)).unwrap();
        assert_eq!(number(), Some(42));
        // Une image importée n'a pas de numéro.
        library.apply(620, Slot::Portrait, &png(2), None).unwrap();
        assert_eq!(number(), None);
        library.apply(620, Slot::Portrait, &png(3), Some(43)).unwrap();
        folder.write("620p.png", b"image d'un autre outil");
        assert_eq!(number(), None);
    }

    #[test]
    fn recognises_animated_images() {
        let animated = |bytes: &[u8]| Artwork::from_bytes(bytes.to_vec()).unwrap().is_animated();
        let png = |blocks: &[&[u8; 4]]| {
            let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
            for name in blocks {
                bytes.extend([0, 0, 0, 2]);
                bytes.extend(*name);
                bytes.extend([1, 2, 0, 0, 0, 0]);
            }
            bytes
        };
        assert!(animated(&png(&[b"IHDR", b"acTL", b"IDAT"])));
        assert!(!animated(&png(&[b"IHDR", b"IDAT", b"acTL"])));
        assert!(!animated(b"\x89PNG\xff\xff\xff\xff"));
        assert!(animated(b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x02\0\0\0"));
        assert!(!animated(b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x10\0\0\0"));
        assert!(!animated(b"RIFF\0\0\0\0WEBPVP8 "));
        assert!(!animated(&[0xff, 0xd8, 0xff, 0]));
    }

    #[test]
    fn apply_then_restore_brings_back_the_previous_image() {
        let folder = Folder::new();
        folder.write("620p.jpg", b"ancienne");
        folder.write("620.png", b"autre emplacement");
        folder.write("6200p.png", b"autre jeu");
        let before = folder.files();
        let library = folder.library();

        library.apply(620, Slot::Portrait, &png(1), None).unwrap();
        library.apply(620, Slot::Portrait, &png(2), None).unwrap();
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
        library.apply(620, Slot::Hero, &png(1), None).unwrap();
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
        library.apply(620, Slot::Portrait, &png(1), None).unwrap();
        folder.write("620p.png", b"v2");
        assert!(!library.restore(620, Slot::Portrait).unwrap());
        library.apply(620, Slot::Portrait, &png(2), None).unwrap();
        library.restore(620, Slot::Portrait).unwrap();
        assert_eq!(folder.files(), [file("620p.png", b"v2")]);
    }

    #[test]
    fn formats_use_names_steam_can_read() {
        let folder = Folder::new();
        let library = folder.library();
        let webp = Artwork::from_bytes(b"RIFF0000WEBPxx".to_vec()).unwrap();
        let jpeg = Artwork::from_bytes(vec![0xff, 0xd8, 0xff, 0]).unwrap();
        library.apply(5, Slot::Hero, &webp, None).unwrap();
        library.apply(5, Slot::Landscape, &jpeg, None).unwrap();
        let names: Vec<_> = folder.files().into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["5.jpg", "5_hero.png"]);
        assert!(matches!(Artwork::from_bytes(b"<html>".to_vec()), Err(Error::UnknownImage)));
    }

    #[test]
    fn an_image_from_the_computer_is_kept_and_restored_like_any_other() {
        let folder = Folder::new();
        let library = folder.library();
        let source = folder.0.join("Ma jaquette été.PNG");
        fs::write(&source, &png(9).bytes).unwrap();
        // L'identifiant d'un jeu que SteamGridDB ne connaît pas n'a rien de particulier.
        library.apply(3_999_999, Slot::Portrait, &Artwork::open(&source).unwrap(), None).unwrap();
        library.keep().unwrap();
        fs::remove_file(&source).unwrap();
        fs::remove_dir_all(library.folder()).unwrap();
        assert_eq!(library.keep().unwrap(), [(3_999_999, Slot::Portrait)]);
        assert_eq!(folder.files(), [file("3999999p.png", &png(9).bytes)]);
        assert!(library.restore(3_999_999, Slot::Portrait).unwrap());

        fs::write(&source, b"GIF89a").unwrap();
        assert!(matches!(Artwork::open(&source), Err(Error::UnknownImage)));
        assert!(matches!(Artwork::open(&folder.0.join("absente.png")), Err(Error::UnknownImage)));
    }

    #[test]
    fn images_from_other_tools_are_recognised() {
        let folder = Folder::new();
        folder.write("620p.jpg", b"ancienne");
        std::thread::sleep(Duration::from_millis(20));
        folder.write("620p.PNG", &png(7).bytes);
        folder.write("620_hero.jpg", &[0xff, 0xd8, 0xff, 1]);
        folder.write("440.png", &png(8).bytes);
        for ignored in ["620_icon.png", "620.json", "620p.steam-grid.tmp", "notes.png"] {
            folder.write(ignored, b"x");
        }
        let library = folder.library();
        let found: Vec<_> =
            library.custom_images().iter().map(|i| (i.app_id, i.slot, i.restorable)).collect();
        assert_eq!(
            found,
            [(440, Slot::Landscape, false), (620, Slot::Portrait, false), (620, Slot::Hero, false)]
        );
        assert_eq!(library.read(440, Slot::Landscape).unwrap(), (png(8).bytes, "image/png"));
        assert_eq!(library.read(620, Slot::Hero).unwrap().1, "image/jpeg");
        assert!(library.read(440, Slot::Hero).is_none());
    }

    #[test]
    fn lost_images_come_back() {
        let folder = Folder::new();
        folder.write("440_hero.jpg", b"autre outil");
        let library = folder.library();
        library.apply(620, Slot::Portrait, &png(1), None).unwrap();
        assert!(library.keep().unwrap().is_empty());
        let before = folder.files();

        fs::remove_dir_all(library.folder()).unwrap();
        assert_eq!(library.keep().unwrap(), [(440, Slot::Hero), (620, Slot::Portrait)]);
        assert_eq!(folder.files(), before);
        assert!(library.custom_images()[1].restorable);
        assert!(library.keep().unwrap().is_empty());

        // La personne n'en voulait plus : l'image ne revient pas.
        library.take_off(440, Slot::Hero).unwrap();
        assert!(library.keep().unwrap().is_empty());
        assert_eq!(folder.files(), [file("620p.png", &png(1).bytes)]);
    }

    #[test]
    fn an_image_changed_elsewhere_replaces_the_kept_copy() {
        let folder = Folder::new();
        folder.write("620p.png", b"v1");
        let library = folder.library();
        library.keep().unwrap();
        fs::remove_file(library.folder().join("620p.png")).unwrap();
        folder.write("620p.jpg", b"version 2");
        assert!(library.keep().unwrap().is_empty());
        assert_eq!(folder.files(), [file("620p.jpg", b"version 2")]);

        fs::remove_file(library.folder().join("620p.jpg")).unwrap();
        assert_eq!(library.keep().unwrap(), [(620, Slot::Portrait)]);
        assert_eq!(folder.files(), [file("620p.jpg", b"version 2")]);

        fs::remove_file(library.folder().join("620p.jpg")).unwrap();
        library.forget_all().unwrap();
        assert!(library.keep().unwrap().is_empty());
        assert!(folder.files().is_empty());
    }

    #[test]
    fn removed_images_stay_away_until_undone() {
        let folder = Folder::new();
        folder.write("620p.png", b"autre outil");
        folder.write("620p.jpg", b"ancien fichier");
        folder.write("620_logo.png", b"logo");
        folder.write("440p.png", b"autre jeu");
        let library = folder.library();
        library.apply(620, Slot::Hero, &png(1), None).unwrap();
        library.keep().unwrap();
        let before = folder.files();

        let one = library.remove_images(&[(620, Slot::Portrait)]).unwrap();
        assert_eq!(one, Removal { removed: 1, failed: 0 });
        assert!(library.keep().unwrap().is_empty());
        let left: Vec<_> = folder.files().into_iter().map(|(name, _)| name).collect();
        assert_eq!(left, ["440p.png", "620_hero.png", "620_logo.png"]);

        library.undo_removal().unwrap();
        assert_eq!(folder.files(), before);
        // L'image de l'app peut toujours être rétablie après un retrait annulé.
        library.remove_images(&[(620, Slot::Hero)]).unwrap();
        library.undo_removal().unwrap();
        assert!(library.restore(620, Slot::Hero).unwrap());
    }

    #[test]
    fn undoing_a_removal_never_replaces_a_newer_image() {
        let folder = Folder::new();
        folder.write("620p.jpg", b"retiree");
        let library = folder.library();
        library.remove_images(&[(620, Slot::Portrait)]).unwrap();
        library.apply(620, Slot::Portrait, &png(2), None).unwrap();
        library.undo_removal().unwrap();
        assert_eq!(folder.files(), [file("620p.png", &png(2).bytes)]);
    }

    #[test]
    fn reset_clears_steam_games_only() {
        let folder = Folder::new();
        for name in ["620p.png", "620.jpg", "440_hero.png", "2147483648p.png", "620.json"] {
            folder.write(name, b"x");
        }
        let library = folder.library();
        library.keep().unwrap();
        // Une image perdue par Steam et encore gardée ne doit pas revenir non plus.
        fs::remove_file(library.folder().join("440_hero.png")).unwrap();
        assert!(library.custom_images().iter().any(|image| image.non_steam));

        assert_eq!(library.reset().unwrap(), Removal { removed: 2, failed: 0 });
        assert!(library.keep().unwrap().is_empty());
        assert_eq!(folder.files(), [file("2147483648p.png", b"x"), file("620.json", b"x")]);

        purge_removed(&folder.0.join("data")).unwrap();
        library.undo_removal().unwrap();
        assert_eq!(folder.files().len(), 2);
    }

    #[test]
    fn only_a_replaced_custom_image_counts_as_previous() {
        let folder = Folder::new();
        folder.write("620p.png", b"autre outil");
        let library = folder.library();
        library.apply(620, Slot::Portrait, &png(1), None).unwrap();
        library.apply(620, Slot::Hero, &png(1), None).unwrap();
        let previous: Vec<_> = library.custom_images().iter().map(|i| i.had_previous).collect();
        assert_eq!(previous, [true, false]);
    }

    #[test]
    fn a_logo_gets_a_place_only_when_steam_has_none() {
        let folder = Folder::new();
        let library = folder.library();
        let position = || fs::read(library.folder().join("620.json")).ok();

        library.apply(620, Slot::Logo, &png(1), None).unwrap();
        assert_eq!(library.custom_images()[0].slot, Slot::Logo);
        assert_eq!(position().unwrap(), LOGO_POSITION);
        library.remove_images(&[(620, Slot::Logo)]).unwrap();
        assert!(folder.files().is_empty());
        library.undo_removal().unwrap();
        assert!(position().is_some());
        library.restore(620, Slot::Logo).unwrap();
        assert!(folder.files().is_empty());

        // La place choisie dans Steam reste, avec ou sans logo.
        folder.write("620.json", b"reglage");
        library.apply(620, Slot::Logo, &png(1), None).unwrap();
        library.restore(620, Slot::Logo).unwrap();
        assert_eq!(folder.files(), [file("620.json", b"reglage")]);
        fs::remove_file(library.folder().join("620.json")).unwrap();

        // Un logo officiel a déjà la sienne.
        let official = folder.0.join("appcache/librarycache/620/abc");
        fs::create_dir_all(&official).unwrap();
        fs::write(official.join("logo.png"), b"x").unwrap();
        library.apply(620, Slot::Logo, &png(1), None).unwrap();
        assert!(position().is_none());
    }

    #[test]
    fn an_icon_replaces_the_one_steam_reads() {
        let folder = Folder::new();
        folder.write_icon(ICON, b"officielle");
        let library = folder.library();
        let shown = || fs::read(folder.icon(ICON)).unwrap();

        library.apply(620, Slot::Icon, &png(1), Some(5)).unwrap();
        library.apply(620, Slot::Icon, &png(2), Some(6)).unwrap();
        assert_eq!(shown(), png(2).bytes);
        let images = library.custom_images();
        assert_eq!((images.len(), images[0].slot, images[0].image), (1, Slot::Icon, Some(6)));
        assert_eq!(library.read(620, Slot::Icon).unwrap().1, "image/png");

        library.remove_images(&[(620, Slot::Icon)]).unwrap();
        assert_eq!(shown(), b"officielle");
        assert!(library.custom_images().is_empty() && library.lost_icons().is_empty());
        library.undo_removal().unwrap();
        assert_eq!(shown(), png(2).bytes);

        assert_eq!(library.reset().unwrap(), Removal { removed: 1, failed: 0 });
        purge_removed(&folder.0.join("data")).unwrap();
        library.undo_removal().unwrap();
        assert_eq!(shown(), b"officielle");

        library.apply(620, Slot::Icon, &png(3), None).unwrap();
        assert!(library.restore(620, Slot::Icon).unwrap());
        assert_eq!(shown(), b"officielle");
        assert_eq!(names(folder.icon(ICON).parent().unwrap()).len(), 1);
    }

    #[test]
    fn nsfw_ratings_follow_their_image() {
        let folder = Folder::new();
        folder.write("440_hero.png", b"autre outil");
        let library = folder.library();
        library.apply(620, Slot::Hero, &png(1), Some(7)).unwrap();
        library.apply(620, Slot::Icon, &png(1), Some(8)).unwrap();
        let rated = || library.custom_images().iter().map(|image| image.nsfw).collect::<Vec<_>>();
        assert_eq!(rated(), [None, None, None]);

        let sizes = library.sizes();
        let rate = |app_id, slot, nsfw| library.rate(&[(app_id, slot, sizes[&(app_id, slot)], nsfw)]).unwrap();
        rate(440, Slot::Hero, false);
        rate(620, Slot::Hero, true);
        rate(620, Slot::Icon, true);
        assert_eq!(rated(), [Some(false), Some(true), Some(true)]);

        // Un retrait annulé ne fait pas oublier ce qu'on savait.
        library.reset().unwrap();
        library.undo_removal().unwrap();
        assert_eq!(rated(), [Some(false), Some(true), Some(true)]);

        // Une autre image a pris la place.
        folder.write("620_hero.png", b"une image d'une autre taille");
        assert_eq!(rated(), [Some(false), None, Some(true)]);
    }

    #[test]
    fn steam_receives_a_png_instead_of_an_ico() {
        let folder = Folder::new();
        let library = folder.library();
        let mut file = ico::IconDir::new(ico::ResourceType::Icon);
        for (size, bmp) in [(16, true), (48, true), (32, false)] {
            let image = ico::IconImage::from_rgba_data(size, size, vec![200; (size * size * 4) as usize]);
            let entry = if bmp { ico::IconDirEntry::encode_as_bmp(&image) } else { ico::IconDirEntry::encode_as_png(&image) };
            file.add_entry(entry.unwrap());
        }
        let mut bytes = Vec::new();
        file.write(&mut bytes).unwrap();
        let artwork = Artwork::from_bytes(bytes).unwrap();

        library.apply(620, Slot::Icon, &artwork, Some(7)).unwrap();
        let shown = fs::read(folder.icon(ICON)).unwrap();
        let image = ico::IconImage::read_png(io::Cursor::new(shown)).unwrap();
        assert_eq!((image.width(), image.rgba_data()[0]), (48, 200));
        assert_eq!(library.custom_images()[0].image, Some(7));

        assert!(matches!(library.apply(620, Slot::Hero, &artwork, None), Err(Error::UnknownImage)));
        let broken = Artwork::from_bytes(vec![0, 0, 1, 0, 1]).unwrap();
        assert!(matches!(library.apply(620, Slot::Icon, &broken, None), Err(Error::UnknownImage)));
        assert_eq!(library.custom_images()[0].image, Some(7));
        // Le fichier téléchargé, lui, reste tel quel.
        let saved = artwork.save_to(&folder.0, "Jeu", "icon").unwrap();
        assert_eq!((saved.extension().unwrap().to_str(), fs::read(&saved).unwrap()), (Some("ico"), artwork.bytes));
    }

    #[test]
    fn an_icon_steam_took_back_is_noticed() {
        let folder = Folder::new();
        folder.write_icon(ICON, b"officielle");
        let library = folder.library();
        library.apply(620, Slot::Icon, &png(1), None).unwrap();

        // Steam a remis la sienne, puis vidé tout son cache.
        folder.write_icon(ICON, b"officielle");
        assert_eq!(library.lost_icons(), [620]);
        assert!(library.custom_images().is_empty());
        library.put_icons_back().unwrap();
        fs::remove_dir_all(folder.0.join("appcache")).unwrap();
        assert_eq!(library.keep().unwrap(), [(620, Slot::Icon)]);
        assert_eq!(fs::read(folder.icon(ICON)).unwrap(), png(1).bytes);

        // Le jeu a une nouvelle icône officielle : c'est elle qui reviendra après un retrait.
        let newer = ICON.replace('0', "f");
        folder.write_icon(&newer, b"nouvelle");
        let library = folder.library_with(&newer);
        assert_eq!(library.lost_icons(), [620]);
        library.put_icons_back().unwrap();
        assert_eq!(fs::read(folder.icon(&newer)).unwrap(), png(1).bytes);
        library.restore(620, Slot::Icon).unwrap();
        assert_eq!(fs::read(folder.icon(&newer)).unwrap(), b"nouvelle");

        // L'icône d'un autre outil n'est ni remplacée ni signalée.
        library.apply(620, Slot::Icon, &png(1), None).unwrap();
        folder.write_icon(&newer, b"autre outil");
        assert!(library.lost_icons().is_empty() && library.keep().unwrap().is_empty());

        library.apply(620, Slot::Icon, &png(1), None).unwrap();
        fs::remove_file(folder.icon(&newer)).unwrap();
        library.forget_lost_icons().unwrap();
        assert!(library.keep().unwrap().is_empty());
    }

    #[test]
    fn a_game_without_a_usable_icon_name_is_refused() {
        let library = Folder::new().library();
        for game in [440, 10] {
            assert!(matches!(library.apply(game, Slot::Icon, &png(1), None), Err(Error::NoIcon)));
        }
    }

    #[test]
    fn account_must_exist_on_this_computer() {
        let folder = Folder::new();
        let open = |id| SteamLibrary::open(&folder.0, id, &folder.0, IconNames::new()).err().unwrap();
        assert!(matches!(open("76561197960265771"), Error::AccountNotOnComputer));
        assert!(matches!(open("12"), Error::InvalidSteamId));
    }

    #[test]
    fn saved_files_have_readable_names_and_replace_nothing() {
        let folder = Folder::new();
        let name = "Baldur's Gate 3: Édition / Test?.";
        let first = png(1).save_to(&folder.0, name, "hero").unwrap();
        let second = png(2).save_to(&folder.0, name, "hero").unwrap();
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
