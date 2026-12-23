//! Recherche d'images sur SteamGridDB.

use crate::{Error, Result};
use reqwest::{header, Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const BASE_URL: &str = "https://www.steamgriddb.com/api/v2";

/// Emplacements d'image de la bibliothèque Steam.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    /// Jaquette verticale.
    Portrait,
    /// Jaquette horizontale.
    Landscape,
    /// Bandeau en haut de la page du jeu.
    Hero,
}

impl Slot {
    fn endpoint(self) -> &'static str {
        match self {
            Slot::Portrait | Slot::Landscape => "grids",
            Slot::Hero => "heroes",
        }
    }

    /// Les deux formes de jaquette partagent la même adresse : seules les dimensions les séparent.
    fn dimensions(self) -> Option<&'static str> {
        match self {
            Slot::Portrait => Some("600x900,342x482,660x930"),
            Slot::Landscape => Some("460x215,920x430"),
            Slot::Hero => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Filters {
    /// Vrai : uniquement du NSFW. Faux : aucun NSFW.
    pub nsfw_only: bool,
    /// Vrai : images fixes et animées. Faux : images fixes seulement.
    pub animated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Image {
    pub id: u64,
    pub url: String,
    pub thumb: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub author: Option<Author>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Author {
    pub name: String,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct ImagePage {
    pub images: Vec<Image>,
    pub has_more: bool,
}

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    data: Vec<Image>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    limit: u64,
}

pub struct SteamGridDb {
    client: Client,
    base_url: String,
    key: String,
}

impl SteamGridDb {
    pub fn new(key: &str) -> Result<Self> {
        Self::with_base_url(key, BASE_URL)
    }

    pub fn with_base_url(key: &str, base_url: &str) -> Result<Self> {
        let key = key.trim();
        if key.is_empty() {
            return Err(Error::MissingGridKey);
        }
        // Refuse les caractères impossibles dans un en-tête HTTP.
        if !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::InvalidGridKey);
        }
        Ok(Self {
            client: Client::builder().timeout(Duration::from_secs(30)).build()?,
            base_url: base_url.trim_end_matches('/').to_owned(),
            key: key.to_owned(),
        })
    }

    /// Images proposées pour un jeu Steam. La première page porte le numéro 0.
    /// Un jeu inconnu de SteamGridDB donne une page vide.
    pub async fn images(
        &self,
        app_id: u32,
        slot: Slot,
        filters: Filters,
        page: u32,
    ) -> Result<ImagePage> {
        let page_text = page.to_string();
        let mut query = vec![
            ("nsfw", if filters.nsfw_only { "true" } else { "false" }),
            ("types", if filters.animated { "static,animated" } else { "static" }),
            ("page", &page_text),
        ];
        if let Some(dimensions) = slot.dimensions() {
            query.push(("dimensions", dimensions));
        }
        let response = self
            .client
            .get(format!("{}/{}/steam/{app_id}", self.base_url, slot.endpoint()))
            .header(header::AUTHORIZATION, format!("Bearer {}", self.key))
            .query(&query)
            .send()
            .await?;
        match response.status() {
            StatusCode::OK => {
                let body: Response = response.json().await?;
                Ok(ImagePage {
                    has_more: !body.data.is_empty() && (u64::from(page) + 1) * body.limit < body.total,
                    images: body.data,
                })
            }
            StatusCode::NOT_FOUND => Ok(ImagePage::default()),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(Error::InvalidGridKey),
            StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
            status => Err(Error::Status(status.as_u16())),
        }
    }

    /// Vérifie la clé avec une recherche quelconque (Portal 2).
    pub async fn check_key(&self) -> Result<()> {
        let filters = Filters { nsfw_only: false, animated: false };
        self.images(620, Slot::Hero, filters, 0).await.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::serve;

    const SAFE: Filters = Filters { nsfw_only: false, animated: false };

    #[tokio::test]
    async fn filters_are_sent_to_the_api() {
        let cases = [
            (Slot::Portrait, false, false, "/grids/steam/620?nsfw=false&types=static&page=0&dimensions=600x900%2C342x482%2C660x930 "),
            (Slot::Landscape, true, false, "/grids/steam/620?nsfw=true&types=static&page=0&dimensions=460x215%2C920x430 "),
            (Slot::Hero, false, true, "/heroes/steam/620?nsfw=false&types=static%2Canimated&page=0 "),
        ];
        for (slot, nsfw_only, animated, expected) in cases {
            let (url, request) = serve("200 OK", r#"{"success":true,"data":[]}"#);
            let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
            db.images(620, slot, Filters { nsfw_only, animated }, 0).await.unwrap();
            let request = request.join().unwrap();
            assert!(request.contains(expected), "{request}");
            assert!(request.contains("authorization: Bearer CLE\r\n"), "{request}");
        }
    }

    #[tokio::test]
    async fn reads_images_and_pagination() {
        let body = r#"{"success":true,"page":0,"total":51,"limit":50,"data":[
            {"id":1,"score":-2,"style":"alternate","width":600,"height":900,"nsfw":false,
             "notes":null,"mime":"image/png","url":"https://cdn2.steamgriddb.com/grid/a.png",
             "thumb":"https://cdn2.steamgriddb.com/thumb/a.jpg","author":{"name":"Zed","steam64":"1"}}]}"#;
        for (page, has_more) in [(0, true), (1, false)] {
            let (url, _) = serve("200 OK", body);
            let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
            let result = db.images(620, Slot::Portrait, SAFE, page).await.unwrap();
            assert_eq!(result.has_more, has_more);
            assert_eq!(result.images[0].author.as_ref().unwrap().name, "Zed");
        }
    }

    #[tokio::test]
    async fn unknown_game_is_empty_and_errors_are_told_apart() {
        let (url, _) = serve("404 Not Found", r#"{"success":false,"errors":["Game not found"]}"#);
        let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
        assert_eq!(db.images(1, Slot::Hero, SAFE, 0).await.unwrap(), ImagePage::default());

        for (status, kind) in [
            ("401 Unauthorized", "invalid_grid_key"),
            ("429 Too Many Requests", "rate_limited"),
            ("502 Bad Gateway", "status"),
        ] {
            let (url, _) = serve(status, "");
            let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
            assert_eq!(db.check_key().await.unwrap_err().kind(), kind);
        }
    }

    #[test]
    fn unusable_keys_are_refused() {
        assert!(matches!(SteamGridDb::new(" "), Err(Error::MissingGridKey)));
        assert!(matches!(SteamGridDb::new("a\nb"), Err(Error::InvalidGridKey)));
    }
}
