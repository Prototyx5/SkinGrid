//! Nouvelles versions de l'app, lues sur la page des versions de GitHub.

use crate::{http, Error, Result};
use reqwest::{header, StatusCode};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Write, path::Path, time::Duration};
use tokio::time::timeout;

pub const RELEASES_URL: &str = "https://github.com/Prototyx5/SkinGrid/releases/";
pub const API_URL: &str = "https://api.github.com/repos/Prototyx5/SkinGrid/releases/latest";
const FILE: &str = "SkinGrid.exe";
/// Sans nouvelle du serveur pendant ce temps, le téléchargement est abandonné.
const SILENCE: Duration = Duration::from_secs(30);

#[derive(Debug, PartialEq, Serialize)]
pub struct Update {
    pub version: String,
    /// Page de la version sur GitHub.
    pub url: String,
    /// Taille du fichier, en octets.
    pub size: u64,
    #[serde(skip)]
    pub file: Download,
}

/// Le nouveau SkinGrid.exe.
#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub url: String,
    pub size: u64,
    /// Empreinte calculée par GitHub. Sans elle, le fichier ne peut pas être vérifié.
    pub sha256: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
    browser_download_url: String,
    digest: Option<String>,
}

/// Dernière version publiée, si elle est plus récente que `current`.
pub async fn newer_than(current: &str, api_url: &str) -> Result<Option<Update>> {
    let request = http::client()?
        .get(api_url)
        .header(header::ACCEPT, "application/vnd.github+json")
        // GitHub refuse les requêtes sans nom d'app.
        .header(header::USER_AGENT, "SkinGrid");
    let response = http::send(request).await?;
    let release: Release = match response.status() {
        StatusCode::OK => http::json(response).await?,
        // Aucune version publiée.
        StatusCode::NOT_FOUND => return Ok(None),
        // GitHub limite le nombre de requêtes par adresse, avec l'un ou l'autre code.
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => return Err(Error::RateLimited),
        status => return Err(Error::Status(status.as_u16())),
    };
    // Le fichier arrive plusieurs minutes après la publication : avant, il n'y a rien à télécharger.
    let file = release.assets.into_iter().find(|asset| asset.name == FILE && asset.state == "uploaded");
    let latest = numbers(&release.tag_name).ok_or(Error::BadResponse)?;
    let Some(file) = file.filter(|_| Some(latest) > numbers(current)) else { return Ok(None) };
    let [major, minor, patch] = latest;
    Ok(Some(Update {
        version: format!("{major}.{minor}.{patch}"),
        url: format!("{RELEASES_URL}tag/{}", release.tag_name),
        size: file.size,
        file: Download {
            url: file.browser_download_url,
            size: file.size,
            sha256: file.digest.and_then(|digest| Some(digest.strip_prefix("sha256:")?.to_lowercase())),
        },
    }))
}

/// Écrit le fichier dans `to`. `progress` reçoit le nombre d'octets reçus et répond `false`
/// pour arrêter : le résultat est alors `false`. Le contenu reste à vérifier.
pub async fn download(file: &Download, to: &Path, mut progress: impl FnMut(u64) -> bool) -> Result<bool> {
    let storage = |error: std::io::Error| Error::Storage(error.to_string());
    let request = http::client()?.get(&file.url).header(header::USER_AGENT, "SkinGrid");
    let mut response = timeout(SILENCE, request.send()).await.map_err(|_| Error::Timeout)??;
    if response.status() != StatusCode::OK {
        return Err(Error::Status(response.status().as_u16()));
    }
    let mut output = File::create(to).map_err(storage)?;
    let mut received = 0;
    while let Some(part) = timeout(SILENCE, response.chunk()).await.map_err(|_| Error::Timeout)?? {
        received += part.len() as u64;
        if received > file.size {
            return Err(Error::Damaged);
        }
        output.write_all(&part).map_err(storage)?;
        if !progress(received) {
            return Ok(false);
        }
    }
    output.sync_all().map_err(storage)?;
    Ok(true)
}

/// Vrai si `version` est plus récente que `current`.
pub fn newer(version: &str, current: &str) -> bool {
    numbers(version).is_some_and(|version| Some(version) > numbers(current))
}

/// Lit `v1.2.3` ou `1.2.3`.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.strip_prefix('v').unwrap_or(version).split('.').map(str::parse);
    let numbers = [parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?];
    parts.next().is_none().then_some(numbers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::serve;

    const READY: &str = r#"{"tag_name":"v0.10.0","assets":[{"name":"SkinGrid.exe","state":"uploaded",
        "size":5,"browser_download_url":"https://example.com/SkinGrid.exe","digest":"sha256:AB12"}]}"#;

    async fn check(current: &str, status: &'static str, body: &'static str) -> Result<Option<Update>> {
        newer_than(current, &serve(status, body).0).await
    }

    #[tokio::test]
    async fn announces_only_newer_versions() {
        let (url, request) = serve("200 OK", READY);
        let update = newer_than("0.9.3", &url).await.unwrap().unwrap();
        assert_eq!(update.version, "0.10.0");
        assert_eq!(update.url, "https://github.com/Prototyx5/SkinGrid/releases/tag/v0.10.0");
        let file = Download { url: "https://example.com/SkinGrid.exe".into(), size: 5, sha256: Some("ab12".into()) };
        assert_eq!((update.size, update.file), (5, file));
        assert!(request.join().unwrap().to_lowercase().contains("user-agent: skingrid"));
        for current in ["0.10.0", "0.10.1", "1.0.0"] {
            assert_eq!(check(current, "200 OK", READY).await.unwrap(), None, "{current}");
        }
    }

    #[tokio::test]
    async fn waits_for_the_file() {
        for body in [
            r#"{"tag_name":"v9.0.0","assets":[]}"#,
            r#"{"tag_name":"v9.0.0","assets":[{"name":"SkinGrid.exe","state":"starter","size":5,"browser_download_url":"","digest":null}]}"#,
            r#"{"tag_name":"v9.0.0","assets":[{"name":"notes.txt","state":"uploaded","size":5,"browser_download_url":"","digest":null}]}"#,
        ] {
            assert_eq!(check("0.6.0", "200 OK", body).await.unwrap(), None, "{body}");
        }
    }

    #[tokio::test]
    async fn explains_failures() {
        assert_eq!(check("0.6.0", "404 Not Found", "").await.unwrap(), None);
        assert!(matches!(check("0.6.0", "403 Forbidden", "").await, Err(Error::RateLimited)));
        let odd = r#"{"tag_name":"../../evil","assets":[]}"#;
        assert!(matches!(check("0.6.0", "200 OK", odd).await, Err(Error::BadResponse)));
    }

    #[tokio::test]
    async fn downloads_the_file() {
        let to = std::env::temp_dir().join(format!("skingrid-download-{}", std::process::id()));
        let file = |status, size| Download { url: serve(status, "hello").0, size, sha256: None };
        let mut seen = 0;
        let hello = file("200 OK", 5);
        let whole = download(&hello, &to, |received| {
            seen = received;
            true
        });
        assert!(whole.await.unwrap());
        assert_eq!((seen, std::fs::read(&to).unwrap()), (5, b"hello".to_vec()));
        assert!(!download(&file("200 OK", 5), &to, |_| false).await.unwrap());
        assert!(matches!(download(&file("200 OK", 4), &to, |_| true).await, Err(Error::Damaged)));
        assert!(matches!(download(&file("404 Not Found", 5), &to, |_| true).await, Err(Error::Status(404))));
        std::fs::remove_file(to).unwrap();
    }
}
