//! Environment and dependency checks.

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::paths::Paths;
use crate::ui;

pub fn run(paths: &Paths) -> Result<()> {
    ui::header("Doctor");
    ui::info(&format!(
        "gsm {} | {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    ));

    if check_writable(&paths.servers_dir) {
        ui::ok(&format!(
            "Directorio de servidores: {}",
            paths.servers_dir.display()
        ));
    } else {
        ui::fail(&format!(
            "No se puede escribir en {}",
            paths.servers_dir.display()
        ));
    }

    if find_in_path("java").is_some() {
        ui::ok("Java encontrado (necesario para Minecraft Java)");
    } else {
        ui::warn("Java no encontrado (solo necesario para Minecraft Java): https://adoptium.net");
    }

    if let Some(steamcmd) = find_steamcmd() {
        ui::ok(&format!("SteamCMD: {}", steamcmd.display()));
    } else {
        ui::warn(
            "SteamCMD no encontrado (necesario para Valheim, Rust, Palworld...): \
             https://developer.valvesoftware.com/wiki/SteamCMD",
        );
    }

    match free_disk_gb(paths.servers_dir.as_path()) {
        Some(gb) if gb >= 5 => ui::ok(&format!("Espacio libre: {gb} GB")),
        Some(gb) => ui::warn(&format!(
            "Espacio libre: {gb} GB (poco para servidores de juegos)"
        )),
        None => ui::info("Espacio libre: no disponible en esta plataforma"),
    }

    println!("\n  Listo. Crea un servidor con: gsm create");
    Ok(())
}

/// Search a binary in `PATH` (adds `.exe` on Windows).
pub fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{binary}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

/// SteamCMD from PATH or from the usual manual install locations.
pub fn find_steamcmd() -> Option<PathBuf> {
    if let Some(found) = find_in_path("steamcmd") {
        return Some(found);
    }
    let mut candidates = vec![PathBuf::from("/usr/games/steamcmd")];
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("steamcmd").join("steamcmd.sh"));
        candidates.push(home.join("steamcmd").join("steamcmd.exe"));
    }
    candidates.into_iter().find(|path| path.is_file())
}

fn check_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".gsm-write-test");
    let writable = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(probe);
    writable
}

#[cfg(unix)]
fn free_disk_gb(path: &Path) -> Option<u64> {
    use nix::sys::statvfs::statvfs;

    let stats = statvfs(path).ok()?;
    let bytes = stats.blocks_available() as u64 * stats.fragment_size() as u64;
    Some(bytes / (1024 * 1024 * 1024))
}

#[cfg(not(unix))]
fn free_disk_gb(_path: &Path) -> Option<u64> {
    None
}
