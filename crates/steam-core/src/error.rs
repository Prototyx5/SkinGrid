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
    #[error("la session Steam est fermée ou a expiré")]
    LoginRequired,
    #[error("connexion à Steam annulée")]
    LoginCancelled,
    #[error("Steam refuse à cette session l'accès à la famille")]
    FamilyRefused,
    #[error("la session Steam appartient à un autre compte")]
    WrongAccount,
    #[error("ce compte ne fait partie d'aucune famille Steam")]
    NoFamily,
    #[error("Steam est introuvable sur cet ordinateur")]
    SteamNotFound,
    #[error("ce compte Steam n'a jamais été utilisé sur cet ordinateur")]
    AccountNotOnComputer,
    #[error("ce fichier n'est pas une image utilisable")]
    UnknownImage,
    #[error("trop de requêtes envoyées")]
    RateLimited,
    #[error("le serveur a répondu avec le code {0}")]
    Status(u16),
    #[error("le serveur met trop de temps à répondre")]
    Timeout,
    #[error("réponse inattendue du serveur")]
    BadResponse,
    #[error("{0}")]
    Network(String),
    #[error("enregistrement impossible : {0}")]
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
            Error::LoginRequired => "login_required",
            Error::LoginCancelled => "login_cancelled",
            Error::FamilyRefused => "family_refused",
            Error::WrongAccount => "wrong_account",
            Error::NoFamily => "no_family",
            Error::SteamNotFound => "steam_not_found",
            Error::AccountNotOnComputer => "account_not_on_computer",
            Error::UnknownImage => "unknown_image",
            Error::RateLimited => "rate_limited",
            Error::Status(_) => "status",
            Error::Timeout => "timeout",
            Error::BadResponse => "bad_response",
            Error::Network(_) => "network",
            Error::Storage(_) => "storage",
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        // L'URL contient la clé : elle ne doit jamais apparaître dans un message.
        let error = error.without_url();
        if error.is_timeout() {
            return Error::Timeout;
        }
        // La cause utile (nom introuvable, certificat refusé...) est la dernière de la chaîne.
        let mut cause: &dyn std::error::Error = &error;
        while let Some(source) = cause.source() {
            cause = source;
        }
        Error::Network(cause.to_string())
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
