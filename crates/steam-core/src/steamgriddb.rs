//! Recherche d'images sur SteamGridDB.

use crate::{http, Error, Result};
use reqwest::{header, Client, StatusCode};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

const BASE_URL: &str = "https://www.steamgriddb.com/api/v2";

/// Emplacements d'image de la bibliothèque Steam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    /// Jaquette verticale.
    Portrait,
    /// Jaquette horizontale.
    Landscape,
    /// Bandeau en haut de la page du jeu.
    Hero,
    /// Nom du jeu, posé sur la bannière.
    Logo,
    /// Petite image de la liste des jeux.
    Icon,
}

impl Slot {
    fn endpoint(self) -> &'static str {
        match self {
            Slot::Portrait | Slot::Landscape => "grids",
            Slot::Hero => "heroes",
            Slot::Logo => "logos",
            Slot::Icon => "icons",
        }
    }

    /// Les deux formes de jaquette partagent la même adresse : seules les dimensions les séparent.
    fn dimensions(self) -> Option<&'static str> {
        match self {
            Slot::Portrait => Some("600x900,342x482,660x930"),
            Slot::Landscape => Some("460x215,920x430"),
            Slot::Hero | Slot::Logo | Slot::Icon => None,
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

impl Filters {
    fn query(self) -> [(&'static str, &'static str); 2] {
        [
            ("nsfw", if self.nsfw_only { "true" } else { "false" }),
            ("types", if self.animated { "static,animated" } else { "static" }),
        ]
    }
}

/// Styles d'image de SteamGridDB. Les bannières n'ont ni `WhiteLogo` ni `NoLogo`.
/// Les quatre derniers sont ceux des logos ; les icônes n'ont ni `White` ni `Black`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Alternate,
    Blurred,
    WhiteLogo,
    /// « Minimal » sur le site.
    Material,
    NoLogo,
    Official,
    White,
    Black,
    Custom,
}

impl Style {
    fn name(self) -> &'static str {
        match self {
            Style::Alternate => "alternate",
            Style::Blurred => "blurred",
            Style::WhiteLogo => "white_logo",
            Style::Material => "material",
            Style::NoLogo => "no_logo",
            Style::Official => "official",
            Style::White => "white",
            Style::Black => "black",
            Style::Custom => "custom",
        }
    }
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
    pub nsfw: bool,
    #[serde(default)]
    pub author: Option<Author>,
}

/// Image déjà dans Steam, dont on ne sait pas encore si SteamGridDB la dit NSFW.
#[derive(Debug, Clone, Copy)]
pub struct Unrated {
    pub app_id: u32,
    /// Numéro SteamGridDB, si l'app l'a noté en posant l'image.
    pub image: Option<u64>,
    /// Taille du fichier en octets : à défaut de numéro, elle suffit à reconnaître une image.
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Author {
    pub name: Option<String>,
    /// Compte Steam de l'auteur : deux auteurs peuvent porter le même nom.
    #[serde(default, deserialize_with = "text")]
    pub steam64: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub avatar: Option<String>,
}

/// Un texte ou un nombre. Toute autre valeur est ignorée, pour ne pas perdre l'image avec elle.
fn text<'de, D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::String(text) => Some(text),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    })
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct ImagePage {
    pub images: Vec<Image>,
    pub has_more: bool,
    /// Nombre total de pages, pour pouvoir les demander toutes.
    pub pages: u64,
}

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    data: Vec<Value>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    limit: u64,
}

/// Une image mal décrite est ignorée au lieu de faire échouer toute la page.
fn read_images(data: Vec<Value>) -> Vec<Image> {
    data.into_iter().filter_map(|image| serde_json::from_value(image).ok()).collect()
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
            client: http::client()?,
            base_url: base_url.trim_end_matches('/').to_owned(),
            key: key.to_owned(),
        })
    }

    /// Renvoie `None` quand SteamGridDB ne connaît pas le jeu.
    async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Option<Response>> {
        let request = self
            .client
            .get(format!("{}/{path}", self.base_url))
            .header(header::AUTHORIZATION, format!("Bearer {}", self.key))
            .query(query);
        let response = http::send(request).await?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(Error::InvalidGridKey),
            StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
            // 207 : une requête sur plusieurs jeux dont certains sont inconnus.
            status if status.is_success() => http::json(response).await.map(Some),
            status => Err(Error::Status(status.as_u16())),
        }
    }

    /// Images proposées pour un jeu Steam. La première page porte le numéro 0.
    /// Un jeu inconnu de SteamGridDB donne une page vide. Sans style demandé, ils sont tous acceptés.
    pub async fn images(
        &self,
        app_id: u32,
        slot: Slot,
        filters: Filters,
        styles: &[Style],
        page: u32,
    ) -> Result<ImagePage> {
        let page_text = page.to_string();
        let styles = styles.iter().map(|style| style.name()).collect::<Vec<_>>().join(",");
        let mut query = filters.query().to_vec();
        query.push(("page", &page_text));
        if let Some(dimensions) = slot.dimensions() {
            query.push(("dimensions", dimensions));
        }
        if !styles.is_empty() {
            query.push(("styles", &styles));
        }
        let Some(body) = self.get(&format!("{}/steam/{app_id}", slot.endpoint()), &query).await?
        else {
            return Ok(ImagePage::default());
        };
        Ok(ImagePage {
            has_more: !body.data.is_empty() && (u64::from(page) + 1) * body.limit < body.total,
            pages: body.total.div_ceil(body.limit.max(1)),
            images: read_images(body.data),
        })
    }

    /// Parmi ces jeux, ceux qui ont au moins une image avec ces filtres.
    pub async fn games_with_images(&self, app_ids: &[u32], filters: Filters) -> Result<Vec<u32>> {
        let mut found = Vec::new();
        let mut remaining = app_ids.to_vec();
        for endpoint in ["grids", "heroes", "logos", "icons"] {
            if remaining.is_empty() {
                break;
            }
            let with_images = self.non_empty(endpoint, &remaining, filters).await?;
            remaining.retain(|id| !with_images.contains(id));
            found.extend(with_images);
        }
        Ok(found)
    }

    async fn non_empty(&self, endpoint: &str, app_ids: &[u32], filters: Filters) -> Result<Vec<u32>> {
        // Ne compte que les formats affichés par l'app : les grids carrées n'ont pas d'emplacement.
        let mut query = filters.query().to_vec();
        if endpoint == "grids" {
            query.push(("dimensions", "600x900,342x482,660x930,460x215,920x430"));
        }
        let mut found = Vec::new();
        let mut batches = vec![app_ids];
        while let Some(batch) = batches.pop() {
            let ids: Vec<_> = batch.iter().map(u32::to_string).collect();
            let path = format!("{endpoint}/steam/{}", ids.join(","));
            let body = self.get(&path, &query).await?;
            if let [id] = batch {
                // Pour un seul jeu, `data` contient directement les images.
                found.extend(body.filter(|body| !body.data.is_empty()).map(|_| *id));
                continue;
            }
            // Pour plusieurs jeux, `data` contient une réponse par jeu, dans l'ordre demandé.
            match body {
                Some(body) if body.data.len() == batch.len() => {
                    let has_images = |game: &Value| {
                        game.get("data").and_then(Value::as_array).is_some_and(|images| !images.is_empty())
                    };
                    let games = batch.iter().zip(&body.data);
                    found.extend(games.filter(|(_, game)| has_images(game)).map(|(id, _)| *id));
                }
                // Un jeu inconnu peut faire refuser tout le lot : on le coupe pour l'isoler.
                _ => {
                    let (left, right) = batch.split_at(batch.len() / 2);
                    batches.extend([right, left]);
                }
            }
        }
        Ok(found)
    }

    /// Cherche ces images, toutes du même emplacement, parmi celles que SteamGridDB dit NSFW.
    /// Une image absente de la réponse n'a pas pu être vérifiée.
    pub async fn rate(&self, slot: Slot, unrated: &[Unrated]) -> Result<Vec<(Unrated, bool)>> {
        let filters = Filters { nsfw_only: true, animated: true };
        let app_ids: Vec<_> = unrated.iter().map(|image| image.app_id).collect();
        // La plupart des jeux n'ont aucune image NSFW : une seule requête les écarte tous.
        let games = self.non_empty(slot.endpoint(), &app_ids, filters).await?;
        let mut rated = Vec::new();
        for image in unrated {
            let nsfw = if games.contains(&image.app_id) {
                self.is_among(slot, filters, image).await?
            } else {
                Some(false)
            };
            rated.extend(nsfw.map(|nsfw| (*image, nsfw)));
        }
        Ok(rated)
    }

    /// Dit si une image fait partie de celles que SteamGridDB propose avec ces filtres.
    async fn is_among(&self, slot: Slot, filters: Filters, wanted: &Unrated) -> Result<Option<bool>> {
        let mut sure = true;
        for page in 0.. {
            let ImagePage { images, has_more, .. } =
                self.images(wanted.app_id, slot, filters, &[], page).await?;
            if wanted.image.is_some() {
                if images.iter().any(|image| Some(image.id) == wanted.image) {
                    return Ok(Some(true));
                }
            } else {
                for image in &images {
                    match self.size(&image.url).await? {
                        Some(size) if size == wanted.size => return Ok(Some(true)),
                        Some(_) => {}
                        None => sure = false,
                    }
                }
            }
            if !has_more {
                break;
            }
        }
        Ok(sure.then_some(false))
    }

    /// Taille d'une image, sans la télécharger. `None` si le serveur ne la donne pas.
    async fn size(&self, url: &str) -> Result<Option<u64>> {
        let response = http::send(self.client.head(url)).await?;
        let length = response.headers().get(header::CONTENT_LENGTH).filter(|_| response.status().is_success());
        Ok(length.and_then(|length| length.to_str().ok()?.parse().ok()))
    }

    /// Vérifie la clé avec une recherche quelconque (Portal 2).
    pub async fn check_key(&self) -> Result<()> {
        let filters = Filters { nsfw_only: false, animated: false };
        self.images(620, Slot::Hero, filters, &[], 0).await.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::{serve, serve_all};

    const SAFE: Filters = Filters { nsfw_only: false, animated: false };

    #[tokio::test]
    async fn filters_are_sent_to_the_api() {
        let cases = [
            (Slot::Portrait, false, false, &[][..], "/grids/steam/620?nsfw=false&types=static&page=0&dimensions=600x900%2C342x482%2C660x930 "),
            (Slot::Landscape, true, false, &[Style::Material, Style::NoLogo], "/grids/steam/620?nsfw=true&types=static&page=0&dimensions=460x215%2C920x430&styles=material%2Cno_logo "),
            (Slot::Hero, false, true, &[Style::Blurred], "/heroes/steam/620?nsfw=false&types=static%2Canimated&page=0&styles=blurred "),
            (Slot::Logo, false, false, &[Style::Official, Style::White], "/logos/steam/620?nsfw=false&types=static&page=0&styles=official%2Cwhite "),
            (Slot::Icon, false, false, &[], "/icons/steam/620?nsfw=false&types=static&page=0 "),
        ];
        for (slot, nsfw_only, animated, styles, expected) in cases {
            let (url, request) = serve("200 OK", r#"{"success":true,"data":[]}"#);
            let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
            db.images(620, slot, Filters { nsfw_only, animated }, styles, 0).await.unwrap();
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
             "thumb":"https://cdn2.steamgriddb.com/thumb/a.jpg","author":{"name":"Zed","steam64":"1","avatar":"https://avatars.steamstatic.com/a.jpg"}},
            {"id":2,"url":"u","thumb":"t","author":{"name":null,"steam64":7,"avatar":false}},
            {"id":3,"url":null,"thumb":null}]}"#;
        for (page, has_more) in [(0, true), (1, false)] {
            let (url, _) = serve("200 OK", body);
            let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
            let result = db.images(620, Slot::Portrait, SAFE, &[], page).await.unwrap();
            assert_eq!(result.pages, 2);
            assert_eq!(result.has_more, has_more);
            assert_eq!(result.images.iter().map(|image| image.id).collect::<Vec<_>>(), [1, 2]);
            let authors: Vec<_> = result.images.iter().map(|image| image.author.clone().unwrap()).collect();
            assert_eq!(authors[0].name.as_deref(), Some("Zed"));
            assert_eq!(authors[0].steam64.as_deref(), Some("1"));
            assert_eq!(authors[0].avatar.as_deref(), Some("https://avatars.steamstatic.com/a.jpg"));
            // Un numéro de compte ou un avatar inattendu ne fait pas perdre l'image.
            assert_eq!(authors[1].steam64.as_deref(), Some("7"));
            assert_eq!(authors[1].avatar, None);
        }
    }

    #[tokio::test]
    async fn unknown_game_is_empty_and_errors_are_told_apart() {
        let (url, _) = serve("404 Not Found", r#"{"success":false,"errors":["Game not found"]}"#);
        let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
        assert_eq!(db.images(1, Slot::Hero, SAFE, &[], 0).await.unwrap(), ImagePage::default());

        for (status, kind) in [
            ("401 Unauthorized", "invalid_grid_key"),
            ("200 OK", "bad_response"),
        ] {
            let (url, _) = serve(status, "");
            let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
            assert_eq!(db.check_key().await.unwrap_err().kind(), kind);
        }
    }

    #[tokio::test]
    async fn passing_errors_are_retried() {
        let ok = r#"{"success":true,"data":[]}"#;
        let (url, requests) =
            serve_all(vec![("502 Bad Gateway", ""), ("429 Too Many Requests", ""), ("200 OK", ok)]);
        SteamGridDb::with_base_url("CLE", &url).unwrap().check_key().await.unwrap();
        assert_eq!(requests.join().unwrap().len(), 3);

        let (url, _) = serve_all(vec![("429 Too Many Requests", ""); 3]);
        let error = SteamGridDb::with_base_url("CLE", &url).unwrap().check_key().await.unwrap_err();
        assert_eq!(error.kind(), "rate_limited");
    }

    #[tokio::test]
    async fn finds_games_that_have_images() {
        let image = r#"{"id":1,"url":"u","thumb":"t"}"#;
        let grids = format!(
            r#"{{"success":true,"data":[{{"success":true,"data":[{image}]}},
               {{"success":true,"data":[]}},{{"success":false,"status":404,"errors":["Game not found"]}}]}}"#
        );
        let heroes = format!(
            r#"{{"success":true,"data":[{{"success":true,"data":[{image}]}},{{"success":false}}]}}"#
        );
        let none = r#"{"success":true,"data":[]}"#;
        let (url, requests) = serve_all(vec![
            ("207 Multi-Status", &grids),
            ("200 OK", &heroes),
            ("200 OK", none),
            ("200 OK", none),
        ]);
        let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
        assert_eq!(db.games_with_images(&[10, 20, 30], SAFE).await.unwrap(), [10, 20]);
        let requests = requests.join().unwrap();
        assert!(requests[0].starts_with("GET /grids/steam/10,20,30?nsfw=false&types=static&dimensions=600x900%2C"));
        assert!(requests[1].starts_with("GET /heroes/steam/20,30?"));
        assert!(requests[2].starts_with("GET /logos/steam/30?"));
        assert!(requests[3].starts_with("GET /icons/steam/30?"));
    }

    #[tokio::test]
    async fn recognises_nsfw_images_by_number_or_by_size() {
        const SIZED: &str = "douze octets";
        let (file, _) = serve_all(vec![("200 OK", "court"), ("200 OK", SIZED)]);
        let has_some = r#"{"success":true,"data":[{"data":[{"id":1}]},{"data":[{"id":1}]},{"data":[]}]}"#;
        let first = r#"{"success":true,"total":2,"limit":1,"data":[{"id":7,"url":"u","thumb":"t","nsfw":true}]}"#;
        let second = r#"{"success":true,"total":2,"limit":1,"data":[{"id":8,"url":"u","thumb":"t","nsfw":true}]}"#;
        let by_size = format!(
            r#"{{"success":true,"data":[{{"id":1,"url":"{file}/a","thumb":"t"}},{{"id":2,"url":"{file}/b","thumb":"t"}}]}}"#
        );
        let (url, requests) =
            serve_all(vec![("200 OK", has_some), ("200 OK", first), ("200 OK", second), ("200 OK", &by_size)]);
        let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
        let wanted = [
            Unrated { app_id: 10, image: Some(8), size: 1 },
            Unrated { app_id: 20, image: None, size: SIZED.len() as u64 },
            Unrated { app_id: 30, image: None, size: 1 },
        ];
        let rated = db.rate(Slot::Portrait, &wanted).await.unwrap();
        assert_eq!(rated.iter().map(|(image, nsfw)| (image.app_id, *nsfw)).collect::<Vec<_>>(), [(10, true), (20, true), (30, false)]);
        let requests = requests.join().unwrap();
        assert!(requests[0].starts_with("GET /grids/steam/10,20,30?nsfw=true&types=static%2Canimated&"));
        assert!(requests[2].starts_with("GET /grids/steam/10?nsfw=true&types=static%2Canimated&page=1&dimensions=600x900%2C"));
    }

    #[tokio::test]
    async fn unreadable_sizes_leave_the_image_unrated() {
        let (file, _) = serve("404 Not Found", "");
        let found: &str = &format!(r#"{{"success":true,"data":[{{"id":1,"url":"{file}/a","thumb":"t"}}]}}"#);
        let (url, _) = serve_all(vec![("200 OK", found), ("200 OK", found)]);
        let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
        let wanted = [Unrated { app_id: 10, image: None, size: 1 }];
        assert!(db.rate(Slot::Hero, &wanted).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn refused_batch_is_split_to_isolate_the_unknown_game() {
        let images = r#"{"success":true,"data":[{"id":1}]}"#;
        let missing = ("404 Not Found", "");
        // grids : lot refusé, puis 10 trouvé et 20 inconnu ; les autres types : 20 inconnu.
        let (url, requests) = serve_all(vec![missing, ("200 OK", images), missing, missing, missing, missing]);
        let db = SteamGridDb::with_base_url("CLE", &url).unwrap();
        assert_eq!(db.games_with_images(&[10, 20], SAFE).await.unwrap(), [10]);
        assert_eq!(requests.join().unwrap().len(), 6);
    }

    #[test]
    fn unusable_keys_are_refused() {
        assert!(matches!(SteamGridDb::new(" "), Err(Error::MissingGridKey)));
        assert!(matches!(SteamGridDb::new("a\nb"), Err(Error::InvalidGridKey)));
    }
}
