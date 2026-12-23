use serde::{ser::SerializeStruct, Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("la clé Steam est absente")]
    MissingKey,
    #[error("Steam a refusé la clé")]
    InvalidKey,
    #[error("la clé SteamGridDB est absente")]
    MissingGridKey,
    #[error("SteamGridDB a refusé la clé")]
    InvalidGridKey,
    #[error("identifiant Steam non reconnu")]
    InvalidSteamId,
    #[error("profil Steam introuvable")]
    ProfileNotFound,
    #[error("la liste des jeux de ce compte est privée")]
    PrivateLibrary,
    #[error("trop de requêtes envoyées")]
    RateLimited,
    #[error("le serveur a répondu avec le code {0}")]
    Status(u16),
    #[error("connexion impossible : {0}")]
    Network(String),
    #[error("stockage des clés : {0}")]
    Storage(String),
}

impl Error {
    pub fn kind(&self) -> &'static str {
        match self {
            Error::MissingKey => "missing_key",
            Error::InvalidKey => "invalid_key",
            Error::MissingGridKey => "missing_grid_key",
            Error::InvalidGridKey => "invalid_grid_key",
            Error::InvalidSteamId => "invalid_steam_id",
            Error::ProfileNotFound => "profile_not_found",
            Error::PrivateLibrary => "private_library",
            Error::RateLimited => "rate_limited",
            Error::Status(_) => "status",
            Error::Network(_) => "network",
            Error::Storage(_) => "storage",
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        // L'URL contient la clé : elle ne doit jamais apparaître dans un message.
        Error::Network(error.without_url().to_string())
    }
}

/// L'interface reçoit `{ kind, message }` et choisit son texte d'après `kind`.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Error", 2)?;
        state.serialize_field("kind", self.kind())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}
