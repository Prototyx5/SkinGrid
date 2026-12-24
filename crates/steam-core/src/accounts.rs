//! Comptes Steam déjà connectés sur cet ordinateur.

use crate::vdf;
use serde::Serialize;
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Account {
    pub steam_id: String,
    pub name: String,
    pub most_recent: bool,
}

/// Dossier d'installation de Steam, lu dans le registre.
#[cfg(windows)]
pub fn steam_path() -> Option<PathBuf> {
    use winreg::{enums::*, RegKey};
    let read = |root, key: &str, value: &str| -> Option<PathBuf> {
        let path: String = RegKey::predef(root).open_subkey(key).ok()?.get_value(value).ok()?;
        let path = PathBuf::from(path);
        path.is_dir().then_some(path)
    };
    read(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath").or_else(|| {
        read(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath")
    })
}

#[cfg(not(windows))]
pub fn steam_path() -> Option<PathBuf> {
    // En développement, un faux dossier Steam peut être indiqué.
    std::env::var_os("STEAM_GRID_STEAM_DIR").map(PathBuf::from)
}

/// Comptes locaux, le dernier utilisé en premier. Vide si Steam est introuvable.
pub fn local_accounts() -> Vec<Account> {
    steam_path()
        .and_then(|path| fs::read(path.join("config").join("loginusers.vdf")).ok())
        .map(|bytes| parse_login_users(&String::from_utf8_lossy(&bytes)))
        .unwrap_or_default()
}

fn parse_login_users(input: &str) -> Vec<Account> {
    let Some(document) = vdf::parse(input) else {
        return Vec::new();
    };
    let Some(users) = document.get("users") else {
        return Vec::new();
    };
    let mut accounts: Vec<Account> = users
        .entries()
        .iter()
        .map(|(steam_id, user)| {
            let field = |key| user.get(key).and_then(vdf::Value::text);
            Account {
                steam_id: steam_id.clone(),
                name: field("PersonaName").unwrap_or(steam_id).to_owned(),
                most_recent: field("MostRecent") == Some("1"),
            }
        })
        .collect();
    accounts.sort_by_key(|account| !account.most_recent);
    accounts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_most_recent_account_first() {
        let accounts = parse_login_users(
            r#""users" {
                "76561198000000001" { "AccountName" "a" "PersonaName" "Ancien" "MostRecent" "0" }
                "76561198000000002" { "AccountName" "b" "PersonaName" "Éloïse" "MostRecent" "1" }
            }"#,
        );
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[0].steam_id, "76561198000000002");
        assert_eq!(accounts[0].name, "Éloïse");
        assert!(accounts[0].most_recent);
    }

    #[test]
    fn unreadable_file_gives_no_account() {
        assert!(parse_login_users("\"users\" {").is_empty());
    }
}
