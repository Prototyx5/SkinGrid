//! Fenêtre de connexion à Steam.
//!
//! La personne se connecte sur le site de Steam : l'app ne voit jamais son mot de passe.
//! Les cookies restent dans un dossier réservé à cette fenêtre, que la déconnexion vide.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use crate::settings::Settings;
use steam_core::{
    family::{WebSession, SESSION_COOKIE, STORE_URL},
    Error, Language, Result,
};
use tauri::{
    webview::NewWindowResponse, AppHandle, Manager, Url, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tokio::time::sleep;

const WINDOW: &str = "steam-login";
const SILENT_WAIT: Duration = Duration::from_secs(15);
const LOGIN_WAIT: Duration = Duration::from_secs(15 * 60);

/// Session en cours, gardée en mémoire tant qu'elle est valable.
#[derive(Default)]
pub struct Session(Mutex<Option<WebSession>>);

impl Session {
    fn set(&self, session: Option<WebSession>) {
        *self.0.lock().unwrap() = session;
    }

    fn valid(&self) -> Option<WebSession> {
        self.0.lock().unwrap().clone().filter(WebSession::is_valid)
    }
}

fn store_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("STEAM_GRID_STORE_URL") {
        return url;
    }
    STORE_URL.to_owned()
}

fn window_error(error: impl ToString) -> Error {
    Error::Storage(error.to_string())
}

/// Seules les pages de Steam peuvent s'ouvrir dans cette fenêtre.
fn is_steam(url: &Url) -> bool {
    if url.as_str() == "about:blank" || url.as_str().starts_with(&store_url()) {
        return true;
    }
    url.scheme() == "https"
        && url.host_str().is_some_and(|host| {
            ["steampowered.com", "steamcommunity.com"]
                .iter()
                .any(|site| host == *site || host.ends_with(&format!(".{site}")))
        })
}

fn open(app: &AppHandle, url: &str, visible: bool) -> Result<WebviewWindow> {
    let data = app.path().app_local_data_dir().map_err(window_error)?.join("steam-session");
    let url = WebviewUrl::External(url.parse().map_err(window_error)?);
    let title = match Settings::language(app) {
        Language::En => "Sign in to Steam (store.steampowered.com)",
        Language::Fr => "Connexion à Steam (store.steampowered.com)",
    };
    WebviewWindowBuilder::new(app, WINDOW, url)
        .title(title)
        .inner_size(980.0, 760.0)
        .center()
        .visible(visible)
        .data_directory(data)
        .on_navigation(is_steam)
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()
        .map_err(window_error)
}

/// Ferme la fenêtre et attend sa disparition, pour pouvoir en rouvrir une aussitôt.
async fn close(app: &AppHandle, window: WebviewWindow) {
    let _ = window.destroy();
    for _ in 0..20 {
        if app.get_webview_window(WINDOW).is_none() {
            break;
        }
        sleep(Duration::from_millis(100)).await;
    }
}

fn read_cookie(window: &WebviewWindow) -> Option<WebSession> {
    let url = store_url().parse().ok()?;
    let cookies = window.cookies_for_url(url).ok()?;
    let cookie = cookies.iter().find(|cookie| cookie.name() == SESSION_COOKIE)?;
    WebSession::from_cookie(cookie.value()).filter(WebSession::is_valid)
}

/// Renvoie la session, en la renouvelant sans bruit si possible.
/// Avec `interactive`, la fenêtre de connexion s'affiche et attend la personne.
pub async fn get(app: &AppHandle, interactive: bool) -> Result<WebSession> {
    let state = app.state::<Session>();
    if let Some(session) = state.valid() {
        return Ok(session);
    }
    if let Some(window) = app.get_webview_window(WINDOW) {
        // Une connexion est déjà en cours.
        let _ = window.set_focus();
        return Err(Error::LoginCancelled);
    }

    let store = store_url();
    let (url, wait) = if interactive {
        (format!("{store}/login/"), LOGIN_WAIT)
    } else if store == STORE_URL {
        // Steam prolonge ici une session déjà ouverte, puis revient à la boutique.
        let mut url = Url::parse("https://login.steampowered.com/jwt/refresh").map_err(window_error)?;
        url.query_pairs_mut().append_pair("redir", &format!("{store}/about/"));
        (url.into(), SILENT_WAIT)
    } else {
        (format!("{store}/jwt/refresh"), SILENT_WAIT)
    };

    let window = open(app, &url, interactive)?;
    let start = Instant::now();
    let result = loop {
        sleep(Duration::from_millis(500)).await;
        if app.get_webview_window(WINDOW).is_none() {
            break Err(Error::LoginCancelled);
        }
        if let Some(session) = read_cookie(&window) {
            break Ok(session);
        }
        if start.elapsed() > wait {
            break Err(Error::LoginRequired);
        }
    };
    close(app, window).await;
    if let Ok(session) = &result {
        state.set(Some(session.clone()));
    }
    result
}

/// Oublie la session en mémoire, par exemple quand Steam ne l'accepte plus.
pub fn forget(app: &AppHandle) {
    app.state::<Session>().set(None);
}

/// Ferme la session et efface les cookies de Steam gardés par l'app.
pub async fn log_out(app: &AppHandle) -> Result<()> {
    forget(app);
    let window = match app.get_webview_window(WINDOW) {
        Some(window) => window,
        None => open(app, "about:blank", false)?,
    };
    let cleared = window.clear_all_browsing_data().map_err(window_error);
    // L'effacement se termine en arrière-plan : la fenêtre doit lui survivre un instant.
    sleep(Duration::from_secs(2)).await;
    close(app, window).await;
    cleared
}
