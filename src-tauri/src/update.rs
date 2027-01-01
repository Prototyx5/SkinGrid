//! Commandes qui annoncent une nouvelle version de l'app et la mettent en place.

use serde::Serialize;
use std::{
    env,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread,
    time::Duration,
};
use steam_core::{
    install,
    update::{self, Update},
    Error, Result,
};
use tauri::{ipc::Channel, AppHandle, Manager, RunEvent, State, WebviewWindow};

/// Temps laissé à la nouvelle version pour s'ouvrir, avant de remettre l'ancienne.
const OPENING: Duration = Duration::from_secs(45);

pub struct Updater {
    /// Lu au lancement : le système peut suivre le fichier quand il change de nom.
    exe: Option<PathBuf>,
    /// Numéro du téléchargement en cours. En changer l'arrête.
    current: AtomicU32,
    restarting: AtomicBool,
}

impl Default for Updater {
    fn default() -> Self {
        Self {
            exe: env::current_exe().ok(),
            current: AtomicU32::default(),
            restarting: AtomicBool::default(),
        }
    }
}

impl Updater {
    fn exe(&self) -> Result<&PathBuf> {
        self.exe.as_ref().ok_or_else(|| Error::Storage("unknown app folder".into()))
    }
}

fn api_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = env::var("STEAM_GRID_UPDATE_URL") {
        return url;
    }
    update::API_URL.to_owned()
}

async fn latest(app: &AppHandle) -> Result<Option<Update>> {
    update::newer_than(&app.package_info().version.to_string(), &api_url()).await
}

#[derive(Serialize)]
pub struct Announce {
    #[serde(flatten)]
    update: Update,
    /// L'app peut écrire dans son dossier, donc se remplacer.
    writable: bool,
}

#[tauri::command]
pub async fn check_update(app: AppHandle, updater: State<'_, Updater>) -> Result<Option<Announce>> {
    let Some(update) = latest(&app).await? else { return Ok(None) };
    let writable = updater.exe().is_ok_and(|exe| install::writable(exe));
    Ok(Some(Announce { update, writable }))
}

/// Télécharge la nouvelle version à côté de l'app. Renvoie `false` si la personne a annulé.
#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    updater: State<'_, Updater>,
    progress: Channel<u64>,
) -> Result<bool> {
    let number = updater.current.fetch_add(1, Ordering::Relaxed) + 1;
    let wanted = || updater.current.load(Ordering::Relaxed) == number;
    let exe = updater.exe()?;
    install::discard(exe);
    let Update { version, file, .. } = latest(&app).await?.ok_or(Error::BadResponse)?;
    let sha256 = file.sha256.clone().ok_or(Error::BadResponse)?;
    if !cfg!(debug_assertions) && !file.url.starts_with(update::RELEASES_URL) {
        return Err(Error::BadResponse);
    }
    if !wanted() {
        return Ok(false);
    }
    let mut percent = 0;
    let result = update::download(&file, &install::new_file(exe), |received| {
        // L'interface n'a pas besoin de connaître chaque paquet reçu.
        let now = received * 100 / file.size.max(1);
        if now != percent {
            percent = now;
            let _ = progress.send(received);
        }
        wanted()
    })
    .await;
    if !wanted() {
        return Ok(false);
    }
    let result = result.and_then(|_| install::prepare(exe, &version, &sha256));
    if result.is_err() {
        install::discard(exe);
    }
    result.map(|()| true)
}

/// Arrête le téléchargement, ou oublie la version déjà prête.
#[tauri::command]
pub fn cancel_update(updater: State<Updater>) {
    updater.current.fetch_add(1, Ordering::Relaxed);
    if let Ok(exe) = updater.exe() {
        install::discard(exe);
    }
}

/// Remplace l'app et ouvre la nouvelle version. En cas d'échec ici, l'app reste ouverte.
#[tauri::command(async)]
pub fn install_update(app: AppHandle, updater: State<Updater>) -> Result<()> {
    let exe = updater.exe()?.clone();
    install::swap(&exe)?;
    updater.restarting.store(true, Ordering::Relaxed);
    // Les deux versions partagent le dossier du navigateur intégré : l'ancienne le libère d'abord.
    for window in app.webview_windows().into_values() {
        let _ = window.destroy();
    }
    thread::spawn(move || {
        install::relaunch(&exe, OPENING);
        app.exit(0);
    });
    Ok(())
}

/// Ce que la dernière mise à jour a donné, à annoncer à l'ouverture.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Installed,
    Failed,
}

/// À appeler une fois l'interface affichée : la nouvelle version a fait ses preuves.
#[tauri::command(async)]
pub fn update_outcome(window: WebviewWindow, updater: State<Updater>) -> Option<Outcome> {
    let argument = env::args().nth(1);
    let replaced = updater.exe().is_ok_and(|exe| install::replaced(exe));
    if argument.as_deref() == Some(install::UPDATED) {
        install::tell_ready();
        let _ = window.set_focus();
    }
    if let Ok(exe) = updater.exe().cloned() {
        // Reste d'un téléchargement interrompu. Effacé avant que le prochain puisse commencer.
        install::discard(&exe);
        thread::spawn(move || install::clean(&exe));
    }
    if argument.as_deref() == Some(install::FAILED) {
        return Some(Outcome::Failed);
    }
    replaced.then_some(Outcome::Installed)
}

/// Met en place, avant d'ouvrir l'app, une version prête depuis la dernière fois.
/// Renvoie `true` si une autre a pris le relais.
pub fn install_prepared(current: &str) -> bool {
    let Ok(exe) = env::current_exe() else { return false };
    if env::args().len() > 1 || !install::prepared(&exe, current) || install::swap(&exe).is_err() {
        return false;
    }
    install::relaunch(&exe, OPENING);
    true
}

/// Sans fenêtre, l'app reste ouverte le temps de voir la nouvelle version répondre.
pub fn on_run_event(app: &AppHandle, event: RunEvent) {
    if let RunEvent::ExitRequested { code: None, api, .. } = event {
        if app.state::<Updater>().restarting.load(Ordering::Relaxed) {
            api.prevent_exit();
        }
    }
}
