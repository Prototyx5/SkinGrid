//! Met à jour un vrai programme pendant qu'il tourne. Ce test joue lui-même l'ancienne et la
//! nouvelle version : la fin de chaque copie dit comment elle doit se comporter.

use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};
use steam_core::install;

const OLD: &[u8] = b"[version: old]";
const GOOD: &[u8] = b"[version: new]";
/// S'ouvre, puis se ferme aussitôt.
const CRASHES: &[u8] = b"[version: bad]";
const HANGS: &[u8] = b"[version: zzz]";

fn main() {
    let exe = env::current_exe().unwrap();
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("old") => run_old(&exe),
        Some(install::UPDATED) => run_new(&exe),
        Some(install::FAILED) => fs::write(beside(&exe, "failed"), "").unwrap(),
        _ => {
            replaces_a_running_program();
            puts_the_old_version_back();
            keeps_the_app_when_the_swap_fails();
            checks_the_file();
            waits_for_the_next_launch();
            println!("install: ok");
        }
    }
}

fn beside(exe: &Path, name: &str) -> PathBuf {
    exe.with_file_name(name)
}

fn run_old(exe: &Path) {
    install::swap(exe).unwrap();
    let opened = install::relaunch(exe, Duration::from_secs(4));
    fs::write(beside(exe, "answer"), opened.to_string()).unwrap();
}

fn run_new(exe: &Path) {
    let program = fs::read(exe).unwrap();
    if program.ends_with(CRASHES) {
        return;
    }
    if program.ends_with(HANGS) {
        sleep(Duration::from_secs(60));
    }
    assert!(install::replaced(exe));
    install::tell_ready();
    install::clean(exe);
    fs::write(beside(exe, "opened"), "").unwrap();
}

/// Prépare un dossier avec l'app et sa nouvelle version, s'il y en a une.
fn folder(name: &str, new: Option<&[u8]>) -> PathBuf {
    let folder = env::temp_dir().join(format!("skingrid-install-{}-{name}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let exe = folder.join("SkinGrid é.exe");
    let program = fs::read(env::current_exe().unwrap()).unwrap();
    write_program(&exe, &[&program, OLD].concat());
    if let Some(new) = new {
        let new = [&program, new].concat();
        write_program(&install::new_file(&exe), &new);
        install::prepare(&exe, "2.0.0", &sha256(&new)).unwrap();
    }
    exe
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn write_program(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn wait_for(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(start.elapsed() < Duration::from_secs(30), "{} never appeared", path.display());
        sleep(Duration::from_millis(50));
    }
}

/// Il ne doit rester que l'app, et ce que les programmes du test ont écrit.
fn assert_only(exe: &Path, version: &[u8]) {
    assert!(fs::read(exe).unwrap().ends_with(version));
    for entry in fs::read_dir(exe.parent().unwrap()).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert!(!name.starts_with("SkinGrid é.exe."), "{name}");
    }
}

fn replaces_a_running_program() {
    let exe = folder("good", Some(GOOD));
    assert!(install::writable(&exe));
    assert!(Command::new(&exe).arg("old").status().unwrap().success());
    wait_for(&beside(&exe, "opened"));
    assert_eq!(fs::read_to_string(beside(&exe, "answer")).unwrap(), "true");
    assert_only(&exe, GOOD);
    fs::remove_dir_all(exe.parent().unwrap()).ok();
}

fn puts_the_old_version_back() {
    for (name, new) in [("crashes", CRASHES), ("hangs", HANGS)] {
        let exe = folder(name, Some(new));
        assert!(Command::new(&exe).arg("old").status().unwrap().success());
        wait_for(&beside(&exe, "failed"));
        assert_eq!(fs::read_to_string(beside(&exe, "answer")).unwrap(), "false", "{name}");
        assert_only(&exe, OLD);
        fs::remove_dir_all(exe.parent().unwrap()).ok();
    }
}

fn keeps_the_app_when_the_swap_fails() {
    let exe = folder("missing", None);
    assert!(install::swap(&exe).is_err());
    assert_only(&exe, OLD);
    fs::remove_dir_all(exe.parent().unwrap()).ok();
    assert!(!install::writable(&exe));
}

fn checks_the_file() {
    let exe = folder("check", Some(GOOD));
    fs::write(install::new_file(&exe), "changed").unwrap();
    assert!(install::swap(&exe).is_err());
    assert!(install::prepare(&exe, "2.0.0", &sha256(b"other")).is_err());
    install::discard(&exe);
    assert_only(&exe, OLD);
    fs::remove_dir_all(exe.parent().unwrap()).ok();
}

fn waits_for_the_next_launch() {
    let exe = folder("later", Some(GOOD));
    assert!(install::prepared(&exe, "1.9.9"));
    // La personne a mis elle-même cette version, ou une plus récente.
    for current in ["2.0.0", "2.0.1"] {
        assert!(!install::prepared(&exe, current));
    }
    install::discard(&exe);
    assert!(!install::prepared(&exe, "1.9.9"));
    fs::remove_dir_all(exe.parent().unwrap()).ok();
}
