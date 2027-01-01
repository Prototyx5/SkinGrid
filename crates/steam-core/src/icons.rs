//! Petites icônes de la liste de jeux de Steam.
//!
//! Steam ne prévoit pas de les changer. Il les lit dans son cache, sous un nom qu'il choisit :
//! l'app y met la sienne à la place. Rien n'empêche Steam de refaire ce cache, d'où les copies
//! gardées ici : elles servent à voir que l'icône est partie et à la remettre.

use crate::{
    artwork::{fingerprint, remove_folder, stamp, storage, Artwork},
    Error, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// Nom que Steam donne à l'icône de chaque jeu, sans extension.
pub type IconNames = HashMap<u32, String>;

const STATE: &str = "icon.json";
const APPLIED: &str = "applied";
const ORIGINAL: &str = "original";

/// Icône posée par l'app.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct State {
    name: String,
    /// Empreinte de l'icône posée.
    applied: String,
    /// Numéro SteamGridDB. Absent pour une image de l'ordinateur.
    image: Option<u64>,
    /// Retirée, mais le retrait peut encore être annulé.
    #[serde(default)]
    removed: bool,
}

#[derive(Debug, PartialEq)]
enum Presence {
    InSteam,
    /// Steam a refait son cache, ou le jeu a une nouvelle icône officielle.
    Lost,
    /// Un autre outil a mis la sienne.
    Replaced,
}

pub(crate) struct Icon {
    pub app_id: u32,
    pub image: Option<u64>,
    pub modified: u64,
    pub size: u64,
}

/// Le cache de Steam est commun à tous les comptes de l'ordinateur.
pub(crate) struct Icons {
    cache: PathBuf,
    store: PathBuf,
    names: IconNames,
}

fn store(data: &Path) -> PathBuf {
    data.join("icons")
}

fn states(store: &Path) -> Vec<(u32, State)> {
    let entries = fs::read_dir(store).into_iter().flatten().flatten();
    let mut states: Vec<_> = entries
        .filter_map(|entry| {
            let app_id = entry.file_name().to_str()?.parse().ok()?;
            let state = serde_json::from_slice(&fs::read(entry.path().join(STATE)).ok()?).ok()?;
            Some((app_id, state))
        })
        .collect();
    states.sort_by_key(|(app_id, _)| *app_id);
    states
}

/// Oublie les icônes retirées : leur retrait ne peut plus être annulé.
pub(crate) fn purge_removed(data: &Path) -> Result<()> {
    Icons::open(Path::new(""), data, IconNames::new()).purge_removed()
}

/// Ce nom vient d'Internet et devient un nom de fichier : seule sa forme habituelle est acceptée.
fn is_name(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl Icons {
    pub fn open(steam: &Path, data: &Path, names: IconNames) -> Self {
        Self {
            cache: steam.join("appcache").join("librarycache"),
            store: store(data),
            names: names.into_iter().filter(|(_, name)| is_name(name)).collect(),
        }
    }

    fn folder(&self, app_id: u32) -> PathBuf {
        self.store.join(app_id.to_string())
    }

    /// Fichier que Steam affiche. Son nom finit par `.jpg` quel que soit son contenu.
    fn file(&self, app_id: u32, name: &str) -> PathBuf {
        self.cache.join(app_id.to_string()).join(format!("{name}.jpg"))
    }

    /// Le nom change quand le jeu reçoit une nouvelle icône officielle.
    fn name<'a>(&'a self, app_id: u32, state: &'a State) -> &'a str {
        self.names.get(&app_id).unwrap_or(&state.name)
    }

    fn state(&self, app_id: u32) -> Option<State> {
        let state = serde_json::from_slice(&fs::read(self.folder(app_id).join(STATE)).ok()?).ok()?;
        Some(state).filter(|state: &State| !state.removed)
    }

    fn write_state(&self, app_id: u32, state: &State) -> Result<()> {
        let bytes = serde_json::to_vec(state).map_err(|e| Error::Storage(e.to_string()))?;
        fs::write(self.folder(app_id).join(STATE), bytes).map_err(storage)
    }

    fn presence(&self, app_id: u32, state: &State) -> Presence {
        let name = self.name(app_id, state);
        let Ok(bytes) = fs::read(self.file(app_id, name)) else { return Presence::Lost };
        if fingerprint(&bytes) == state.applied {
            return Presence::InSteam;
        }
        let original = fs::read(self.folder(app_id).join(ORIGINAL)).ok();
        if name != state.name || original.is_none_or(|original| original == bytes) {
            Presence::Lost
        } else {
            Presence::Replaced
        }
    }

    fn in_steam(&self, app_id: u32) -> Option<State> {
        self.state(app_id).filter(|state| self.presence(app_id, state) == Presence::InSteam)
    }

    fn with(&self, wanted: Presence) -> Vec<(u32, State)> {
        states(&self.store)
            .into_iter()
            .filter(|(app_id, state)| !state.removed && self.presence(*app_id, state) == wanted)
            .collect()
    }

    /// Steam remet son icône s'il voit qu'on écrit dans son fichier : il faut le remplacer d'un coup.
    fn place(&self, app_id: u32, name: &str, bytes: &[u8]) -> Result<()> {
        let file = self.file(app_id, name);
        let temporary = file.with_extension("jpg_temp");
        fs::create_dir_all(self.cache.join(app_id.to_string())).map_err(storage)?;
        fs::write(&temporary, bytes).and_then(|_| fs::rename(&temporary, file)).map_err(|error| {
            let _ = fs::remove_file(&temporary);
            storage(error)
        })
    }

    /// Garde l'icône que Steam affiche maintenant, à la place d'une ancienne copie.
    fn keep_original(&self, app_id: u32, name: &str) -> Result<()> {
        let original = self.folder(app_id).join(ORIGINAL);
        match fs::read(self.file(app_id, name)) {
            Ok(bytes) => fs::write(original, bytes).map_err(storage),
            // Pas encore téléchargée par Steam.
            Err(_) => {
                let _ = fs::remove_file(original);
                Ok(())
            }
        }
    }

    /// Remet l'icône de Steam. Sans copie, il suffit d'effacer la nôtre : Steam la retélécharge.
    fn put_original(&self, app_id: u32, name: &str) -> Result<()> {
        match fs::read(self.folder(app_id).join(ORIGINAL)) {
            Ok(bytes) => self.place(app_id, name, &bytes),
            Err(_) => fs::remove_file(self.file(app_id, name)).map_err(storage),
        }
    }

    pub fn apply(&self, app_id: u32, artwork: &Artwork, image: Option<u64>) -> Result<()> {
        let bytes = artwork.for_steam()?;
        let previous = self.in_steam(app_id);
        let name = match (self.names.get(&app_id), &previous) {
            (Some(name), _) => name.clone(),
            (None, Some(state)) => state.name.clone(),
            (None, None) => return Err(Error::NoIcon),
        };
        let folder = self.folder(app_id);
        // Si l'app remplace sa propre icône, la copie de départ reste la bonne.
        if previous.is_none() {
            remove_folder(&folder)?;
            fs::create_dir_all(&folder).map_err(storage)?;
            self.keep_original(app_id, &name)?;
        }
        self.place(app_id, &name, &bytes)?;
        fs::write(folder.join(APPLIED), &bytes).map_err(storage)?;
        let applied = fingerprint(&bytes);
        self.write_state(app_id, &State { name, applied, image, removed: false })
    }

    pub fn list(&self) -> Vec<Icon> {
        self.with(Presence::InSteam)
            .into_iter()
            .map(|(app_id, state)| {
                let file = fs::metadata(self.file(app_id, self.name(app_id, &state)));
                let (size, modified) = file.map_or((0, 0), |data| stamp(&data));
                Icon { app_id, image: state.image, modified, size }
            })
            .collect()
    }

    pub fn read(&self, app_id: u32) -> Option<Artwork> {
        let state = self.in_steam(app_id)?;
        Artwork::from_bytes(fs::read(self.file(app_id, self.name(app_id, &state))).ok()?).ok()
    }

    /// Jeux dont Steam a remis l'icône d'origine.
    pub fn lost(&self) -> Vec<u32> {
        self.with(Presence::Lost).into_iter().map(|(app_id, _)| app_id).collect()
    }

    /// Remet les icônes que Steam a perdues. Renvoie leurs jeux.
    pub fn put_back(&self) -> Result<Vec<u32>> {
        let lost = self.with(Presence::Lost);
        for (app_id, state) in &lost {
            let name = self.name(*app_id, state).to_owned();
            let applied = fs::read(self.folder(*app_id).join(APPLIED)).map_err(storage)?;
            // L'icône officielle a pu changer entre-temps. Un cache vide ne fait pas oublier l'ancienne.
            if self.file(*app_id, &name).is_file() || name != state.name {
                self.keep_original(*app_id, &name)?;
            }
            self.place(*app_id, &name, &applied)?;
            self.write_state(*app_id, &State { name, ..state.clone() })?;
        }
        Ok(lost.into_iter().map(|(app_id, _)| app_id).collect())
    }

    /// Ne cherche plus à remettre les icônes que Steam a perdues.
    pub fn forget_lost(&self) -> Result<()> {
        self.lost().into_iter().try_for_each(|app_id| remove_folder(&self.folder(app_id)))
    }

    /// Remet l'icône de Steam pour de bon. Renvoie faux si celle de l'app n'y est pas.
    pub fn restore(&self, app_id: u32) -> Result<bool> {
        let Some(state) = self.in_steam(app_id) else { return Ok(false) };
        self.put_original(app_id, self.name(app_id, &state))?;
        remove_folder(&self.folder(app_id))?;
        Ok(true)
    }

    /// Comme `restore`, mais `undo_removal` peut revenir en arrière.
    pub fn remove(&self, app_id: u32) -> Result<()> {
        let Some(state) = self.in_steam(app_id) else { return Ok(()) };
        self.put_original(app_id, self.name(app_id, &state))?;
        self.write_state(app_id, &State { removed: true, ..state })
    }

    pub fn purge_removed(&self) -> Result<()> {
        states(&self.store)
            .iter()
            .filter(|(_, state)| state.removed)
            .try_for_each(|(app_id, _)| remove_folder(&self.folder(*app_id)))
    }

    pub fn undo_removal(&self) -> Result<()> {
        for (app_id, state) in states(&self.store).into_iter().filter(|(_, state)| state.removed) {
            let applied = fs::read(self.folder(app_id).join(APPLIED)).map_err(storage)?;
            self.place(app_id, self.name(app_id, &state), &applied)?;
            self.write_state(app_id, &State { removed: false, ..state })?;
        }
        Ok(())
    }
}
