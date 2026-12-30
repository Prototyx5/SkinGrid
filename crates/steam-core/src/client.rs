//! Redémarrage du programme Steam, qui ne relit les images qu'à son lancement.

use crate::{accounts, Error, Result};
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

/// Steam enregistre ses données avant de se fermer : il lui faut parfois plusieurs secondes.
const PATIENCE: Duration = Duration::from_secs(30);
const PAUSE: Duration = Duration::from_millis(500);

/// Ce que l'app demande au système. Séparé pour tester l'enchaînement sans Steam.
trait System {
    fn game_running(&self) -> bool;
    fn steam_running(&self) -> Result<bool>;
    fn launch(&self, arguments: &[&str]) -> Result<()>;
}

/// Ferme Steam puis le relance, ou le lance s'il était fermé. Ne ferme jamais un jeu en cours.
pub fn restart() -> Result<()> {
    let steam = accounts::steam_path().ok_or(Error::SteamNotFound)?;
    restart_with(&system::Real::new(&steam), PATIENCE, PAUSE)
}

fn restart_with(system: &impl System, patience: Duration, pause: Duration) -> Result<()> {
    if system.steam_running()? {
        if system.game_running() {
            return Err(Error::GameRunning);
        }
        system.launch(&["-shutdown"])?;
        let start = Instant::now();
        while system.steam_running()? {
            if start.elapsed() > patience {
                return Err(Error::SteamStillOpen);
            }
            thread::sleep(pause);
        }
    }
    system.launch(&[])
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    /// Évite qu'une console noire apparaisse un instant.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn storage(error: std::io::Error) -> Error {
        Error::Storage(error.to_string())
    }

    pub struct Real(PathBuf);

    impl Real {
        pub fn new(steam: &Path) -> Self {
            Self(steam.join("steam.exe"))
        }
    }

    impl System for Real {
        fn game_running(&self) -> bool {
            RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(r"Software\Valve\Steam")
                .and_then(|key| key.get_value::<u32, _>("RunningAppID"))
                .is_ok_and(|game| game != 0)
        }

        fn steam_running(&self) -> Result<bool> {
            process_running("steam.exe")
        }

        fn launch(&self, arguments: &[&str]) -> Result<()> {
            Command::new(&self.0).args(arguments).spawn().map(drop).map_err(storage)
        }
    }

    pub(super) fn process_running(name: &str) -> Result<bool> {
        let output = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(storage)?;
        // Sans résultat, tasklist affiche une phrase dans la langue de Windows, sans ce nom.
        Ok(String::from_utf8_lossy(&output.stdout).to_lowercase().contains(&name.to_lowercase()))
    }
}

/// En développement, il n'y a pas de vrai Steam : rien n'est lancé.
#[cfg(not(windows))]
mod system {
    use super::*;

    pub struct Real;

    impl Real {
        pub fn new(_steam: &Path) -> Self {
            Self
        }
    }

    impl System for Real {
        fn game_running(&self) -> bool {
            false
        }
        fn steam_running(&self) -> Result<bool> {
            Ok(false)
        }
        fn launch(&self, _arguments: &[&str]) -> Result<()> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// Faux Steam qui se ferme après quelques vérifications.
    #[derive(Default)]
    struct Fake {
        checks_left: Cell<u32>,
        game: bool,
        launched: RefCell<Vec<String>>,
    }

    impl System for Fake {
        fn game_running(&self) -> bool {
            self.game
        }
        fn steam_running(&self) -> Result<bool> {
            let left = self.checks_left.get();
            self.checks_left.set(left.saturating_sub(1));
            Ok(left > 0)
        }
        fn launch(&self, arguments: &[&str]) -> Result<()> {
            self.launched.borrow_mut().push(arguments.join(" "));
            Ok(())
        }
    }

    fn run(checks_left: u32, game: bool) -> (Result<()>, Vec<String>) {
        let fake = Fake { checks_left: Cell::new(checks_left), game, ..Fake::default() };
        let result = restart_with(&fake, Duration::from_millis(40), Duration::from_millis(1));
        (result, fake.launched.into_inner())
    }

    #[test]
    fn waits_for_steam_to_close_before_opening_it_again() {
        let (result, launched) = run(4, false);
        assert!(result.is_ok());
        assert_eq!(launched, ["-shutdown", ""]);
    }

    #[test]
    fn opens_steam_when_it_was_closed() {
        let (result, launched) = run(0, false);
        assert!(result.is_ok());
        assert_eq!(launched, [""]);
    }

    #[test]
    fn never_closes_a_running_game() {
        let (result, launched) = run(4, true);
        assert!(matches!(result, Err(Error::GameRunning)));
        assert!(launched.is_empty());
    }

    #[test]
    fn gives_up_when_steam_stays_open() {
        let (result, launched) = run(u32::MAX, false);
        assert!(matches!(result, Err(Error::SteamStillOpen)));
        assert_eq!(launched, ["-shutdown"]);
    }

    #[cfg(windows)]
    #[test]
    fn finds_running_processes() {
        assert!(system::process_running("svchost.exe").unwrap());
        assert!(!system::process_running("skingrid-absent.exe").unwrap());
    }
}
