//! Nouvelles versions de l'app, lues sur la page des versions de GitHub.

use crate::{http, Error, Result};
use reqwest::{header, StatusCode};
use serde::{Deserialize, Serialize};

pub const RELEASES_URL: &str = "https://github.com/Prototyx5/SkinGrid/releases/";
pub const API_URL: &str = "https://api.github.com/repos/Prototyx5/SkinGrid/releases/latest";
const FILE: &str = "SkinGrid.exe";

#[derive(Debug, PartialEq, Serialize)]
pub struct Update {
    pub version: String,
    /// Page de la version sur GitHub.
    pub url: String,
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
    let ready = release.assets.iter().any(|asset| asset.name == FILE && asset.state == "uploaded");
    let latest = numbers(&release.tag_name).ok_or(Error::BadResponse)?;
    if !ready || Some(latest) <= numbers(current) {
        return Ok(None);
    }
    let [major, minor, patch] = latest;
    Ok(Some(Update {
        version: format!("{major}.{minor}.{patch}"),
        url: format!("{RELEASES_URL}tag/{}", release.tag_name),
    }))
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

    const READY: &str = r#"{"tag_name":"v0.10.0","assets":[{"name":"SkinGrid.exe","state":"uploaded"}]}"#;

    async fn check(current: &str, status: &'static str, body: &'static str) -> Result<Option<Update>> {
        newer_than(current, &serve(status, body).0).await
    }

    #[tokio::test]
    async fn announces_only_newer_versions() {
        let (url, request) = serve("200 OK", READY);
        let update = newer_than("0.9.3", &url).await.unwrap().unwrap();
        assert_eq!(update.version, "0.10.0");
        assert_eq!(update.url, "https://github.com/Prototyx5/SkinGrid/releases/tag/v0.10.0");
        assert!(request.join().unwrap().to_lowercase().contains("user-agent: skingrid"));
        for current in ["0.10.0", "0.10.1", "1.0.0"] {
            assert_eq!(check(current, "200 OK", READY).await.unwrap(), None, "{current}");
        }
    }

    #[tokio::test]
    async fn waits_for_the_file() {
        for body in [
            r#"{"tag_name":"v9.0.0","assets":[]}"#,
            r#"{"tag_name":"v9.0.0","assets":[{"name":"SkinGrid.exe","state":"starter"}]}"#,
            r#"{"tag_name":"v9.0.0","assets":[{"name":"notes.txt","state":"uploaded"}]}"#,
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
}
