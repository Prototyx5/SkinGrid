//! Remplacement de l'app par sa nouvelle version, sans installateur.
//!
//! Windows refuse d'effacer un programme ouvert, mais accepte de le renommer. L'ancien fichier
//! reste donc à côté du nouveau, et n'est effacé que par une nouvelle version qui s'est ouverte.

use crate::{update::newer, Error, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

/// L'app vient d'être remplacée : l'ancienne attend qu'elle réponde.
pub const UPDATED: &str = "--updated";
/// La nouvelle version ne s'est pas ouverte : l'ancienne a repris sa place.
pub const FAILED: &str = "--update-failed";
/// Réponse de la nouvelle version à l'ancienne.
const READY: &str = "ready";
/// Une fenêtre qui se ferme peut gêner un instant la suivante.
const ATTEMPTS: u32 = 3;

fn storage(error: impl ToString) -> Error {
    Error::Storage(error.to_string())
}

fn beside(exe: &Path, suffix: &str) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Nouvelle version, pas encore en place. Dans le même dossier, un simple renommage suffit.
pub fn new_file(exe: &Path) -> PathBuf {
    beside(exe, ".new")
}

fn old_file(exe: &Path) -> PathBuf {
    beside(exe, ".old")
}

/// Écrit quand la nouvelle version est entière : son numéro et son empreinte.
fn ready_file(exe: &Path) -> PathBuf {
    beside(exe, ".ready")
}

/// Vrai si l'app peut écrire dans son dossier.
pub fn writable(exe: &Path) -> bool {
    let probe = beside(exe, ".test");
    let created = File::create(&probe).is_ok();
    created && fs::remove_file(probe).is_ok()
}

/// Compare la nouvelle version à l'empreinte donnée par GitHub.
fn verify(exe: &Path, sha256: &str) -> Result<()> {
    let mut hasher = Sha256::new();
    io::copy(&mut File::open(new_file(exe)).map_err(storage)?, &mut hasher).map_err(storage)?;
    let found: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if found == sha256 { Ok(()) } else { Err(Error::Damaged) }
}

/// La nouvelle version est entière. Si l'app se ferme avant, elle la trouvera au prochain lancement.
pub fn prepare(exe: &Path, version: &str, sha256: &str) -> Result<()> {
    verify(exe, sha256)?;
    fs::write(ready_file(exe), format!("{version} {sha256}")).map_err(storage)
}

/// Version prête à prendre la place de l'app. Une version plus ancienne que l'app est ignorée :
/// la personne a pu remplacer le fichier elle-même entre-temps.
pub fn prepared(exe: &Path, current: &str) -> bool {
    let note = fs::read_to_string(ready_file(exe)).unwrap_or_default();
    note.split_once(' ').is_some_and(|(version, _)| newer(version, current))
}

/// Met la nouvelle version à la place de l'app. En cas d'échec, l'app est toujours là.
pub fn swap(exe: &Path) -> Result<()> {
    let note = fs::read_to_string(ready_file(exe)).map_err(storage)?;
    let (_, sha256) = note.split_once(' ').ok_or(Error::Damaged)?;
    verify(exe, sha256)?;
    let (new, old) = (new_file(exe), old_file(exe));
    if old.exists() {
        fs::remove_file(&old).map_err(storage)?;
    }
    // Ailleurs que sous Windows, un fichier téléchargé n'a pas le droit de s'ouvrir.
    #[cfg(unix)]
    fs::set_permissions(&new, fs::metadata(exe).map_err(storage)?.permissions()).map_err(storage)?;
    fs::rename(exe, &old).map_err(storage)?;
    fs::rename(&new, exe).map_err(|error| {
        let _ = fs::rename(&old, exe);
        storage(error)
    })?;
    discard(exe);
    Ok(())
}

/// Défait `swap`.
fn put_back(exe: &Path) -> io::Result<()> {
    let (new, old) = (new_file(exe), old_file(exe));
    if !old.exists() {
        return Ok(());
    }
    // Un antivirus a pu retirer la nouvelle version : il n'y a alors rien à écarter.
    let _ = fs::rename(exe, &new);
    fs::rename(&old, exe)?;
    discard(exe);
    Ok(())
}

/// Ouvre la nouvelle version et attend qu'elle réponde. Sinon, remet et rouvre l'ancienne.
/// À appeler quand l'app n'a plus de fenêtre.
pub fn relaunch(exe: &Path, wait: Duration) -> bool {
    let opened = opens(exe, wait);
    if !opened && put_back(exe).is_ok() {
        let _ = Command::new(exe).arg(FAILED).spawn();
    }
    opened
}

fn opens(exe: &Path, wait: Duration) -> bool {
    for attempt in 0..ATTEMPTS {
        thread::sleep(Duration::from_secs(attempt.into()));
        let child = Command::new(exe).arg(UPDATED).stdin(Stdio::null()).stdout(Stdio::piped()).spawn();
        let Ok(mut child) = child else { continue };
        match answer(&mut child, wait) {
            Some(true) => return true,
            Some(false) => {}
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
    false
}

/// `Some(false)` : elle s'est fermée sans répondre. `None` : elle est ouverte mais ne répond pas.
fn answer(child: &mut Child, wait: Duration) -> Option<bool> {
    let output = child.stdout.take()?;
    let (send, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(io::Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let start = Instant::now();
    while start.elapsed() < wait {
        match lines.recv_timeout(Duration::from_millis(100)) {
            Ok(line) if line.trim() == READY => return Some(true),
            Err(RecvTimeoutError::Disconnected) => thread::sleep(Duration::from_millis(100)),
            _ => {}
        }
        if child.try_wait().is_ok_and(|status| status.is_some()) {
            // La réponse a pu arriver juste avant la fermeture.
            return Some(lines.try_iter().any(|line| line.trim() == READY));
        }
    }
    None
}

/// La nouvelle version dit à l'ancienne qu'elle s'est bien ouverte.
pub fn tell_ready() {
    // L'ancienne version n'écoute plus : rien à faire.
    let _ = writeln!(io::stdout(), "{READY}").and_then(|()| io::stdout().flush());
}

/// Vrai si l'app a remplacé une version plus ancienne, encore à effacer.
pub fn replaced(exe: &Path) -> bool {
    old_file(exe).exists()
}

/// Efface la nouvelle version téléchargée.
pub fn discard(exe: &Path) {
    let _ = fs::remove_file(ready_file(exe));
    let _ = fs::remove_file(new_file(exe));
}

/// Efface l'ancienne version, qui peut mettre un instant à se fermer.
pub fn clean(exe: &Path) {
    for _ in 0..20 {
        if !replaced(exe) || fs::remove_file(old_file(exe)).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(500));
    }
}
