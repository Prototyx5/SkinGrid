//! Clés personnelles, gardées dans le Gestionnaire d'identification de Windows.
//! Sur les autres systèmes (développement), elles restent en mémoire.

use crate::Result;

#[derive(Debug, Clone, Copy)]
pub enum Secret {
    Steam,
    SteamGridDb,
}

impl Secret {
    fn name(self) -> &'static str {
        match self {
            Secret::Steam => "steam-web-api",
            Secret::SteamGridDb => "steamgriddb",
        }
    }
}

#[cfg(windows)]
mod store {
    use crate::{Error, Result};
    use keyring::Entry;

    fn entry(name: &str) -> Result<Entry> {
        // Ancien nom de l'app : le changer ferait perdre les clés déjà enregistrées.
        Entry::new("steam-grid", name).map_err(|e| Error::Storage(e.to_string()))
    }

    pub fn load(name: &str) -> Result<Option<String>> {
        match entry(name)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::Storage(e.to_string())),
        }
    }

    pub fn save(name: &str, value: &str) -> Result<()> {
        entry(name)?.set_password(value).map_err(|e| Error::Storage(e.to_string()))
    }
}

#[cfg(not(windows))]
mod store {
    use crate::Result;
    use std::{collections::BTreeMap, sync::Mutex};

    static STORE: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

    pub fn load(name: &str) -> Result<Option<String>> {
        Ok(STORE.lock().unwrap().get(name).cloned())
    }

    pub fn save(name: &str, value: &str) -> Result<()> {
        STORE.lock().unwrap().insert(name.to_owned(), value.to_owned());
        Ok(())
    }
}

pub fn load(secret: Secret) -> Result<Option<String>> {
    store::load(secret.name())
}

pub fn save(secret: Secret, value: &str) -> Result<()> {
    store::save(secret.name(), value)
}

#[cfg(test)]
mod tests {
    #[test]
    fn saved_value_can_be_read_back() {
        super::store::save("test-entry", "valeur").unwrap();
        assert_eq!(super::store::load("test-entry").unwrap().as_deref(), Some("valeur"));
        assert_eq!(super::store::load("test-absent").unwrap(), None);
    }
}
