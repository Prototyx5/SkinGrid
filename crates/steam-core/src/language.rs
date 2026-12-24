use serde::{Deserialize, Serialize};

/// Langue de l'app, transmise aux services qui traduisent leurs réponses.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Fr,
}

impl Language {
    /// Nom que Steam donne à cette langue.
    pub(crate) fn steam_name(self) -> &'static str {
        match self {
            Language::En => "english",
            Language::Fr => "french",
        }
    }
}
