//! Appels à l'API web de Steam.

use crate::{Error, Result};
use reqwest::{Client, StatusCode};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;
use std::time::Duration;

const BASE_URL: &str = "https://api.steampowered.com";
const STORE_ASSETS_URL: &str = "https://shared.steamstatic.com/store_item_assets/";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    #[serde(alias = "appid")]
    pub app_id: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default, alias = "playtime_forever")]
    pub playtime_minutes: u32,
}

#[derive(Deserialize)]
struct Envelope<T> {
    response: T,
}

#[derive(Deserialize)]
struct OwnedGames {
    game_count: Option<u32>,
    #[serde(default)]
    games: Vec<Game>,
}

/// Images officielles d'un jeu, telles que la boutique les annonce.
/// Les jeux récents ont une adresse impossible à deviner depuis leur numéro.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StoreImages {
    pub app_id: u32,
    /// Jaquette verticale, puis bannière.
    pub covers: Vec<String>,
    pub hero: Option<String>,
}

#[derive(Deserialize)]
struct StoreItems {
    #[serde(default)]
    store_items: Vec<StoreItem>,
}

#[derive(Deserialize)]
struct StoreItem {
    #[serde(default)]
    appid: u32,
    assets: Option<StoreAssets>,
}

#[derive(Deserialize)]
struct StoreAssets {
    #[serde(default)]
    asset_url_format: String,
    library_capsule: Option<String>,
    header: Option<String>,
    library_hero: Option<String>,
}

impl StoreItem {
    fn images(self) -> Option<StoreImages> {
        let assets = self.assets?;
        let format = assets.asset_url_format;
        if !format.starts_with("steam/apps/") || !format.contains("${FILENAME}") {
            return None;
        }
        let url = |file: String| format!("{STORE_ASSETS_URL}{}", format.replace("${FILENAME}", &file));
        Some(StoreImages {
            app_id: self.appid,
            covers: [assets.library_capsule, assets.header].into_iter().flatten().map(url).collect(),
            hero: assets.library_hero.map(url),
        })
    }
}

#[derive(Deserialize)]
struct Vanity {
    steamid: Option<String>,
}

pub struct SteamApi {
    client: Client,
    base_url: String,
    key: String,
}

impl SteamApi {
    pub fn new(key: &str) -> Result<Self> {
        Self::with_base_url(key, BASE_URL)
    }

    pub fn with_base_url(key: &str, base_url: &str) -> Result<Self> {
        let key = key.trim();
        if key.is_empty() {
            return Err(Error::MissingKey);
        }
        Ok(Self {
            client: Client::builder().timeout(Duration::from_secs(30)).build()?,
            base_url: base_url.trim_end_matches('/').to_owned(),
            key: key.to_owned(),
        })
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T> {
        let response = self
            .client
            .get(format!("{}/{path}", self.base_url))
            .query(&[("key", self.key.as_str()), ("format", "json")])
            .query(query)
            .send()
            .await?;
        match response.status() {
            StatusCode::OK => Ok(response.json::<Envelope<T>>().await?.response),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(Error::InvalidKey),
            StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
            status => Err(Error::Status(status.as_u16())),
        }
    }

    /// Accepte un SteamID64, un nom personnalisé ou l'adresse d'un profil.
    pub async fn resolve_steam_id(&self, input: &str) -> Result<String> {
        match parse_profile(input)? {
            Profile::Id(id) => Ok(id),
            Profile::Vanity(name) => self
                .get::<Vanity>("ISteamUser/ResolveVanityURL/v1/", &[("vanityurl", &name)])
                .await?
                .steamid
                .ok_or(Error::ProfileNotFound),
        }
    }

    /// Jeux possédés, installés ou non, triés par nom.
    pub async fn owned_games(&self, steam_id: &str) -> Result<Vec<Game>> {
        let owned: OwnedGames = self
            .get(
                "IPlayerService/GetOwnedGames/v1/",
                &[
                    ("steamid", steam_id),
                    ("include_appinfo", "true"),
                    ("include_played_free_games", "true"),
                ],
            )
            .await?;
        // Steam renvoie une réponse vide, sans erreur, quand la liste est privée.
        if owned.game_count.is_none() {
            return Err(Error::PrivateLibrary);
        }
        let mut games = owned.games;
        for game in &mut games {
            if game.name.trim().is_empty() {
                game.name = format!("App {}", game.app_id);
            }
        }
        games.sort_by_cached_key(|game| game.name.to_lowercase());
        Ok(games)
    }

    /// Images officielles de plusieurs jeux. Ceux que la boutique ne connaît plus sont absents.
    pub async fn store_images(&self, app_ids: &[u32]) -> Result<Vec<StoreImages>> {
        let ids: Vec<_> = app_ids.iter().map(|id| json!({ "appid": id })).collect();
        let input = json!({
            "ids": ids,
            "context": { "language": "french", "country_code": "FR" },
            "data_request": { "include_assets": true },
        });
        let items: StoreItems = self
            .get("IStoreBrowseService/GetItems/v1/", &[("input_json", &input.to_string())])
            .await?;
        Ok(items.store_items.into_iter().filter_map(StoreItem::images).collect())
    }
}

#[derive(Debug, PartialEq)]
enum Profile {
    Id(String),
    Vanity(String),
}

fn parse_profile(input: &str) -> Result<Profile> {
    let input = input.trim();
    let is_id = |s: &str| s.len() == 17 && s.starts_with("7656") && s.bytes().all(|b| b.is_ascii_digit());
    let is_name = |s: &str| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };

    if let Some((_, path)) = input.split_once("steamcommunity.com/") {
        let mut parts = path.split(['/', '?', '#']);
        return match (parts.next(), parts.next()) {
            (Some("profiles"), Some(id)) if is_id(id) => Ok(Profile::Id(id.to_owned())),
            (Some("id"), Some(name)) if is_name(name) => Ok(Profile::Vanity(name.to_owned())),
            _ => Err(Error::InvalidSteamId),
        };
    }
    if is_id(input) {
        Ok(Profile::Id(input.to_owned()))
    } else if is_name(input) {
        Ok(Profile::Vanity(input.to_owned()))
    } else {
        Err(Error::InvalidSteamId)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server;
    use std::thread::JoinHandle;

    const ID: &str = "76561198000000001";

    fn serve(status: &'static str, body: &'static str) -> (SteamApi, JoinHandle<String>) {
        let (url, request) = test_server::serve(status, body);
        (SteamApi::with_base_url(" CLE ", &url).unwrap(), request)
    }

    #[tokio::test]
    async fn lists_owned_games_sorted_by_name() {
        let (api, request) = serve(
            "200 OK",
            r#"{"response":{"game_count":3,"games":[
                {"appid":620,"name":"Portal 2","playtime_forever":90,"img_icon_url":"x"},
                {"appid":10,"name":"counter-strike","playtime_forever":0},
                {"appid":99}]}}"#,
        );
        let games = api.owned_games(ID).await.unwrap();
        let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["App 99", "counter-strike", "Portal 2"]);
        assert_eq!(games[2].playtime_minutes, 90);
        let request = request.join().unwrap();
        for part in ["key=CLE&", "steamid=76561198000000001", "include_appinfo=true"] {
            assert!(request.contains(part), "{request}");
        }
    }

    #[tokio::test]
    async fn empty_response_means_private_library() {
        let (api, _) = serve("200 OK", r#"{"response":{}}"#);
        assert!(matches!(api.owned_games(ID).await, Err(Error::PrivateLibrary)));
    }

    #[tokio::test]
    async fn account_without_games_is_not_an_error() {
        let (api, _) = serve("200 OK", r#"{"response":{"game_count":0}}"#);
        assert_eq!(api.owned_games(ID).await.unwrap(), []);
    }

    #[tokio::test]
    async fn http_errors_are_told_apart() {
        for (status, kind) in [
            ("401 Unauthorized", "invalid_key"),
            ("403 Forbidden", "invalid_key"),
            ("429 Too Many Requests", "rate_limited"),
            ("500 Internal Server Error", "status"),
        ] {
            let (api, _) = serve(status, "");
            assert_eq!(api.owned_games(ID).await.unwrap_err().kind(), kind);
        }
    }

    #[tokio::test]
    async fn network_error_never_shows_the_key() {
        let api = SteamApi::with_base_url("SECRET", "http://127.0.0.1:1").unwrap();
        let error = api.owned_games(ID).await.unwrap_err();
        assert_eq!(error.kind(), "network");
        assert!(!format!("{error} {error:?}").contains("SECRET"));
    }

    #[tokio::test]
    async fn vanity_name_is_resolved() {
        let (api, _) = serve("200 OK", r#"{"response":{"steamid":"76561198000000001","success":1}}"#);
        let id = api.resolve_steam_id("https://steamcommunity.com/id/gabe/").await.unwrap();
        assert_eq!(id, ID);
        let (api, _) = serve("200 OK", r#"{"response":{"success":42,"message":"No match"}}"#);
        assert!(matches!(api.resolve_steam_id("inconnu").await, Err(Error::ProfileNotFound)));
    }

    #[tokio::test]
    async fn store_images_use_the_announced_address() {
        let (api, request) = serve(
            "200 OK",
            r#"{"response":{"store_items":[
                {"id":5,"success":1,"appid":5,"assets":{
                    "asset_url_format":"steam/apps/5/${FILENAME}?t=9",
                    "library_capsule":"abc/library_capsule.jpg","header":"def/header.jpg"}},
                {"id":6,"success":15},
                {"id":7,"success":1,"appid":7,"assets":{
                    "asset_url_format":"https://example.com/${FILENAME}","header":"x.jpg"}}]}}"#,
        );
        let images = api.store_images(&[5, 6, 7]).await.unwrap();
        let base = "https://shared.steamstatic.com/store_item_assets/steam/apps/5";
        assert_eq!(
            images,
            [StoreImages {
                app_id: 5,
                covers: vec![
                    format!("{base}/abc/library_capsule.jpg?t=9"),
                    format!("{base}/def/header.jpg?t=9"),
                ],
                hero: None,
            }]
        );
        assert!(request.join().unwrap().contains("input_json=%7B"));
    }

    #[test]
    fn profile_formats() {
        let id = Profile::Id(ID.into());
        assert_eq!(parse_profile(&format!(" {ID} ")).unwrap(), id);
        assert_eq!(parse_profile(&format!("https://steamcommunity.com/profiles/{ID}/games")).unwrap(), id);
        for bad in ["", "a b", "https://steamcommunity.com/app/620", "https://example.com/id/x"] {
            assert!(parse_profile(bad).is_err(), "{bad}");
        }
    }
}
