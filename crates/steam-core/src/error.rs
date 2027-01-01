use serde::{ser::SerializeStruct, Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the Steam key is missing")]
    MissingKey,
    #[error("Steam rejected the key")]
    InvalidKey,
    #[error("the SteamGridDB key is missing")]
    MissingGridKey,
    #[error("SteamGridDB rejected the key")]
    InvalidGridKey,
    #[error("unrecognised Steam ID")]
    InvalidSteamId,
    #[error("Steam profile not found")]
    ProfileNotFound,
    #[error("this account's game list is private")]
    PrivateLibrary,
    #[error("the Steam session is closed or has expired")]
    LoginRequired,
    #[error("Steam sign-in cancelled")]
    LoginCancelled,
    #[error("Steam denies this session access to the family")]
    FamilyRefused,
    #[error("the Steam session belongs to another account")]
    WrongAccount,
    #[error("this account is not in a Steam family")]
    NoFamily,
    #[error("Steam was not found on this computer")]
    SteamNotFound,
    #[error("this Steam account was never used on this computer")]
    AccountNotOnComputer,
    #[error("a game is running")]
    GameRunning,
    #[error("Steam did not close")]
    SteamStillOpen,
    #[error("Steam has no icon for this game")]
    NoIcon,
    #[error("this file is not a usable image")]
    UnknownImage,
    #[error("the downloaded file is damaged")]
    Damaged,
    #[error("too many requests")]
    RateLimited,
    #[error("the server answered with code {0}")]
    Status(u16),
    #[error("the server took too long to answer")]
    Timeout,
    #[error("unexpected server response")]
    BadResponse,
    #[error("{0}")]
    Network(String),
    #[error("could not save: {0}")]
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
            Error::GameRunning => "game_running",
            Error::SteamStillOpen => "steam_still_open",
            Error::NoIcon => "no_icon",
            Error::UnknownImage => "unknown_image",
            Error::Damaged => "damaged",
            Error::RateLimited => "rate_limited",
            Error::Status(_) => "status",
            Error::Timeout => "timeout",
            Error::BadResponse => "bad_response",
            Error::Network(_) => "network",
            Error::Storage(_) => "storage",
        }
    }

    /// Précision propre à cette erreur, que l'interface ajoute à son texte.
    fn detail(&self) -> String {
        match self {
            Error::Status(code) => code.to_string(),
            Error::Network(cause) | Error::Storage(cause) => cause.clone(),
            _ => String::new(),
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

/// L'interface reçoit `{ kind, detail }` et choisit son texte d'après `kind`.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Error", 2)?;
        state.serialize_field("kind", self.kind())?;
        state.serialize_field("detail", &self.detail())?;
        state.end()
    }
}
