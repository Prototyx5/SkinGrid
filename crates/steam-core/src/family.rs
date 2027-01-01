//! Jeux partagés par la famille Steam.
//!
//! La clé d'API ne donne pas accès au groupe familial : il faut la session web de la personne.

use crate::{
    api::{Game, SteamApi},
    Error, Result,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

pub const STORE_URL: &str = "https://store.steampowered.com";
/// Cookie que Steam pose sur la boutique après la connexion.
pub const SESSION_COOKIE: &str = "steamLoginSecure";

/// Session ouverte sur la boutique. Elle donne accès au compte : elle ne quitte pas la mémoire.
#[derive(Clone)]
pub struct WebSession {
    pub steam_id: String,
    jwt: String,
    expires: u64,
}

impl WebSession {
    /// Lit la valeur du cookie, de la forme `SteamID||JWT`.
    pub fn from_cookie(value: &str) -> Option<Self> {
        let value = value.replace("%7C", "|").replace("%7c", "|");
        let (steam_id, jwt) = value.split_once("||")?;
        let payload = URL_SAFE_NO_PAD.decode(jwt.split('.').nth(1)?).ok()?;
        let claims: Value = serde_json::from_slice(&payload).ok()?;
        Some(Self {
            steam_id: steam_id.to_owned(),
            jwt: jwt.to_owned(),
            expires: claims.get("exp")?.as_u64()?,
        })
    }

    /// Faux dans la dernière minute, pour ne pas échouer au milieu d'une requête.
    pub fn is_valid(&self) -> bool {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
        self.expires > now + 60
    }

    /// Jeton accepté par l'API web. Depuis décembre 2026, la boutique n'en fournit plus d'autre
    /// que celui de son cookie de session.
    pub fn access_token(&self) -> &str {
        &self.jwt
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct FamilyGame {
    #[serde(flatten)]
    pub game: Game,
    /// SteamID, puis nom une fois celui-ci connu, des membres qui possèdent le jeu.
    pub owners: Vec<String>,
}

#[derive(Deserialize)]
struct Group {
    #[serde(default)]
    family_groupid: String,
}

#[derive(Deserialize)]
struct SharedLibrary {
    #[serde(default)]
    apps: Vec<SharedApp>,
}

#[derive(Deserialize)]
struct SharedApp {
    appid: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    owner_steamids: Vec<String>,
    #[serde(default)]
    exclude_reason: u32,
    #[serde(default)]
    img_icon_hash: String,
}

/// Jeux que la famille partage et que la personne ne possède pas, triés par nom.
/// `api` doit utiliser le jeton de [`WebSession::access_token`].
pub async fn shared_games(api: &SteamApi, steam_id: &str) -> Result<Vec<FamilyGame>> {
    let group: Group = api
        .get(
            "IFamilyGroupsService/GetFamilyGroupForUser/v1/",
            &[("include_family_group_response", "true")],
        )
        .await?;
    if group.family_groupid.is_empty() || group.family_groupid == "0" {
        return Err(Error::NoFamily);
    }
    let library: SharedLibrary = api
        .get(
            "IFamilyGroupsService/GetSharedLibraryApps/v1/",
            &[
                ("family_groupid", &group.family_groupid),
                ("include_own", "true"),
                ("include_excluded", "false"),
                ("include_free", "false"),
                ("language", api.language.steam_name()),
            ],
        )
        .await?;
    let mut games: Vec<_> = library
        .apps
        .into_iter()
        .filter(|app| app.exclude_reason == 0 && !app.owner_steamids.iter().any(|id| id == steam_id))
        .map(|app| FamilyGame {
            game: Game { app_id: app.appid, name: app.name, playtime_minutes: 0, icon: app.img_icon_hash }
                .named(),
            owners: app.owner_steamids,
        })
        .collect();
    games.sort_by_cached_key(|shared| shared.game.name.to_lowercase());

    // Les noms sont un confort : sans eux, la liste reste utile.
    let mut ids: Vec<_> = games.iter().flat_map(|shared| shared.owners.clone()).collect();
    ids.sort();
    ids.dedup();
    let names = api.player_names(&ids).await.unwrap_or_default();
    for shared in &mut games {
        shared.owners = shared.owners.iter().filter_map(|id| names.get(id).cloned()).collect();
    }
    Ok(games)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::{serve, serve_all};

    fn cookie(expires: u64) -> String {
        let payload = URL_SAFE_NO_PAD.encode(format!(r#"{{"exp":{expires},"aud":["web:store"]}}"#));
        format!("76561198000000001%7C%7Ce30.{payload}.sig")
    }

    #[test]
    fn session_is_read_from_the_cookie() {
        let session = WebSession::from_cookie(&cookie(4_000_000_000)).unwrap();
        assert_eq!(session.steam_id, "76561198000000001");
        assert!(session.access_token().starts_with("e30.") && session.access_token().ends_with(".sig"));
        assert!(session.is_valid());
        assert!(!WebSession::from_cookie(&cookie(1_000)).unwrap().is_valid());
        for bad in ["", "1%7C%7Cabc", "deleted"] {
            assert!(WebSession::from_cookie(bad).is_none());
        }
    }

    #[tokio::test]
    async fn lists_only_games_shared_by_others() {
        let (url, requests) = serve_all(vec![
            ("200 OK", r#"{"response":{"family_groupid":"99"}}"#),
            ("200 OK", r#"{"response":{"apps":[
                {"appid":3,"name":"Zelda-like","owner_steamids":["11","12"],"exclude_reason":0},
                {"appid":1,"name":"Abysses","owner_steamids":["11"],"img_icon_hash":"ab"},
                {"appid":2,"name":"Exclu","owner_steamids":["11"],"exclude_reason":3},
                {"appid":4,"name":"Déjà à moi","owner_steamids":["10","11"]}]}}"#),
            ("200 OK", r#"{"response":{"players":[{"steamid":"11","personaname":"Zoé"}]}}"#),
        ]);
        let api = SteamApi::with_access_token("JETON", &url).unwrap();
        let games = shared_games(&api, "10").await.unwrap();
        let summary: Vec<_> =
            games.iter().map(|g| (g.game.name.as_str(), g.owners.join(","))).collect();
        assert_eq!(summary, [("Abysses", "Zoé".to_owned()), ("Zelda-like", "Zoé".to_owned())]);
        assert_eq!(games[0].game.icon, "ab");
        let requests = requests.join().unwrap();
        assert!(requests[1].contains("access_token=JETON") && requests[1].contains("family_groupid=99"));
        assert!(!requests[1].contains("key="));
    }

    #[tokio::test]
    async fn missing_family_and_expired_session_are_reported() {
        let (url, _) = serve("200 OK", r#"{"response":{"is_not_member_of_any_group":true}}"#);
        let api = SteamApi::with_access_token("JETON", &url).unwrap();
        assert!(matches!(shared_games(&api, "10").await, Err(Error::NoFamily)));
        let (url, _) = serve("401 Unauthorized", "");
        let api = SteamApi::with_access_token("JETON", &url).unwrap();
        assert!(matches!(shared_games(&api, "10").await, Err(Error::LoginRequired)));
    }
}
