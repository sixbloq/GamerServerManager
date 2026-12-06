//! High-level server operations used by the CLI.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};

use crate::catalog;
use crate::cli::CreateArgs;
use crate::config::{self, Server};
use crate::doctor;
use crate::generator;
use crate::paths::Paths;
use crate::process::{self, Status};
use crate::ui;

/// `Mi Servidor 2` -> `mi_servidor_2`, `Valheim Épico` -> `valheim_epico`.
pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut pending_separator = false;
    for ch in text.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_separator && !out.is_empty() {
                out.push('_');
            }
            out.push(ch);
            pending_separator = false;
        } else if let Some(folded) = ascii_fold(ch) {
            if pending_separator && !out.is_empty() {
                out.push('_');
            }
            out.push_str(folded);
            pending_separator = false;
        } else {
            pending_separator = true;
        }
    }
    out
}

fn ascii_fold(ch: char) -> Option<&'static str> {
    match ch {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => Some("a"),
        'é' | 'è' | 'ë' | 'ê' => Some("e"),
        'í' | 'ì' | 'ï' | 'î' => Some("i"),
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => Some("o"),
        'ú' | 'ù' | 'ü' | 'û' => Some("u"),
        'ñ' => Some("n"),
        'ç' => Some("c"),
        _ => None,
    }
}

pub fn validate_name(name: &str) -> Result<()> {
    let length = name.chars().count();
    if !(3..=40).contains(&length) {
        bail!("el nombre debe tener entre 3 y 40 caracteres");
    }
    if name
        .chars()
        .any(|ch| !(ch.is_alphanumeric() || " ._-()".contains(ch)))
    {
        bail!("el nombre solo admite letras, números, espacios y . _ - ( )");
    }
    Ok(())
}

pub fn create(paths: &Paths, args: CreateArgs) -> Result<()> {
    let game = match args.game.as_deref() {
        Some(id) => catalog::find(id)
            .with_context(|| format!("juego desconocido {id:?}; usa `gsm catalog`"))?,
        None => {
            if args.no_input {
                bail!("falta el juego: gsm create <juego> --name ... --no-input");
            }
            catalog::print_catalog();
            let choice = ui::ask("Juego (id del catálogo)", None)?;
            catalog::find(&choice).with_context(|| format!("juego desconocido {choice:?}"))?
        }
    };

    let name = match args.name {
        Some(name) => name,
        None if args.no_input => bail!("falta --name"),
        None => ui::ask("Nombre del servidor", None)?,
    };
    validate_name(&name)?;

    let port = match args.port {
        Some(port) => {
            if !(1024..=65535).contains(&port) {
                bail!("el puerto debe estar entre 1024 y 65535");
            }
            port
        }
        None if args.no_input => game.default_port,
        None => ui::ask_int("Puerto", game.default_port as u32, 1024, 65535)? as u16,
    };

    let max_players = match args.players {
        Some(players) if (1..=500).contains(&players) => players,
        Some(_) => bail!("los jugadores deben estar entre 1 y 500"),
        None if args.no_input => 10,
        None => ui::ask_int("Jugadores máximos", 10, 1, 500)?,
    };

    let ram_mb = match args.ram {
        Some(ram) if (256..=65536).contains(&ram) => ram,
        Some(_) => bail!("la RAM debe estar entre 256 y 65536 MB"),
        None if args.no_input => game.min_ram_mb.max(1024),
        None => ui::ask_int("RAM (MB)", game.min_ram_mb.max(1024), 256, 65536)?,
    };

    let password = if let Some(password) = args.password {
        Some(password)
    } else if game.needs_password() && !args.no_input {
        Some(ui::ask("Contraseña del servidor", Some("changeme"))?)
    } else {
        None
    };

    let custom_command = if game.id == "custom" {
        match args.command {
            Some(command) => Some(command),
            None if args.no_input => bail!("el juego custom requiere --command"),
            None => Some(ui::ask("Comando de lanzamiento", None)?),
        }
    } else {
        args.command
    };

    let id = slugify(&name);
    if id.is_empty() {
        bail!("el nombre no produce un id válido");
    }
    let dir = paths.server_dir(&id);
    if dir.exists() {
        bail!("ya existe un servidor con id {id:?} en {}", dir.display());
    }

    paths.ensure()?;
    std::fs::create_dir_all(dir.join("logs"))?;

    let server = Server {
        id,
        name,
        game_id: game.id.to_string(),
        game_name: game.name.to_string(),
        port,
        max_players,
        ram_mb,
        password,
        custom_command,
        created_at: Utc::now().to_rfc3339(),
    };

    server.save(&dir.join("server.json"))?;
    let created = generator::write_server_files(&server, &dir)?;

    ui::header("Servidor creado");
    ui::ok(&format!("{}  [{}]", server.name, server.game_name));
    ui::info(&format!("ID: {}", server.id));
    ui::info(&format!("Directorio: {}", dir.display()));
    ui::info(&format!(
        "Puerto: {} | Jugadores: {} | RAM: {} MB",
        server.port, server.max_players, server.ram_mb
    ));
    for file in created {
        ui::info(file);
    }
    println!("\n  Arranca con:  gsm start {}", server.id);
    Ok(())
}

pub fn list(paths: &Paths) -> Result<()> {
    let servers = config::load_all(&paths.servers_dir)?;
    if servers.is_empty() {
        println!("No hay servidores todavía. Crea uno con: gsm create");
        return Ok(());
    }
    ui::header(&format!("Servidores ({})", servers.len()));
    println!(
        "  {:<20} {:<24} {:<7} {:<9} JUEGO",
        "ID", "NOMBRE", "PUERTO", "ESTADO"
    );
    for server in &servers {
        let dir = paths.server_dir(&server.id);
        let state = process::status(&dir).label();
        println!(
            "  {:<20} {:<24} {:<7} {:<9} {}",
            server.id, server.name, server.port, state, server.game_name
        );
    }
    Ok(())
}

pub fn info(paths: &Paths, id: &str) -> Result<()> {
    let server = config::find(&paths.servers_dir, id)?;
    let dir = paths.server_dir(id);
    ui::header(&format!("Servidor {}", server.name));
    ui::info(&format!("ID:           {}", server.id));
    ui::info(&format!(
        "Juego:        {} ({})",
        server.game_name, server.game_id
    ));
    ui::info(&format!("Puerto:       {}", server.port));
    ui::info(&format!("Jugadores:    {}", server.max_players));
    ui::info(&format!("RAM:          {} MB", server.ram_mb));
    ui::info(&format!("Creado:       {}", server.created_at));
    ui::info(&format!("Directorio:   {}", dir.display()));
    match process::status(&dir) {
        Status::Running(pid) => ui::ok(&format!(
            "Estado:       running (pid {}, desde {})",
            pid.pid,
            format_since(&pid.started_at)
        )),
        Status::Stale => ui::warn("Estado:       PID obsoleto"),
        Status::Stopped => ui::info("Estado:       stopped"),
    }
    Ok(())
}

pub fn start(paths: &Paths, id: &str) -> Result<()> {
    let server = config::find(&paths.servers_dir, id)?;
    let dir = paths.server_dir(id);
    process::start(&server, &dir)
}

pub fn stop(paths: &Paths, id: &str, timeout_secs: u64) -> Result<()> {
    let dir = paths.server_dir(id);
    if !dir.join("server.json").is_file() {
        bail!("no existe el servidor {id:?}");
    }
    process::stop(&dir, Duration::from_secs(timeout_secs))
}

pub fn restart(paths: &Paths, id: &str) -> Result<()> {
    let dir = paths.server_dir(id);
    if matches!(process::status(&dir), Status::Running(_)) {
        process::stop(&dir, Duration::from_secs(10))?;
    }
    start(paths, id)
}

pub fn status(paths: &Paths, id: Option<&str>) -> Result<()> {
    let servers = match id {
        Some(id) => vec![config::find(&paths.servers_dir, id)?],
        None => config::load_all(&paths.servers_dir)?,
    };
    if servers.is_empty() {
        println!("No hay servidores todavía.");
        return Ok(());
    }
    for server in &servers {
        let dir = paths.server_dir(&server.id);
        match process::status(&dir) {
            Status::Running(pid) => ui::ok(&format!(
                "{} ({}) corriendo — pid {}, desde {}",
                server.name,
                server.id,
                pid.pid,
                format_since(&pid.started_at)
            )),
            Status::Stale => ui::warn(&format!("{} ({}) PID obsoleto", server.name, server.id)),
            Status::Stopped => ui::info(&format!("{} ({}) detenido", server.name, server.id)),
        }
    }
    Ok(())
}

pub fn logs(paths: &Paths, id: &str, follow: bool, lines: usize) -> Result<()> {
    let dir = paths.server_dir(id);
    if !dir.join("server.json").is_file() {
        bail!("no existe el servidor {id:?}");
    }
    if follow {
        process::follow_logs(&dir)
    } else {
        process::print_logs(&dir, lines)
    }
}

pub fn delete(paths: &Paths, id: &str, yes: bool) -> Result<()> {
    let server = config::find(&paths.servers_dir, id)?;
    let dir = paths.server_dir(id);
    if let Status::Running(pid) = process::status(&dir) {
        bail!(
            "el servidor está corriendo (pid {}); páralo antes de borrarlo",
            pid.pid
        );
    }
    if !yes
        && !ui::confirm(
            &format!("¿Borrar {:?} y todo su contenido?", server.name),
            false,
        )?
    {
        println!("Cancelado.");
        return Ok(());
    }
    std::fs::remove_dir_all(&dir)?;
    ui::ok(&format!("Servidor {:?} eliminado", server.name));
    Ok(())
}

pub fn install(paths: &Paths, id: &str) -> Result<()> {
    let server = config::find(&paths.servers_dir, id)?;
    let game = catalog::find(&server.game_id)
        .with_context(|| format!("juego desconocido {:?}", server.game_id))?;
    let Some(app_id) = game.steam_app_id else {
        bail!(
            "{} no se descarga con SteamCMD; consulta: {}",
            game.name,
            game.notes
        );
    };
    let steamcmd = doctor::find_steamcmd()
        .context("steamcmd no está instalado; instálalo desde https://developer.valvesoftware.com/wiki/SteamCMD")?;
    let dir = paths.server_dir(id);

    println!(
        "  Ejecutando {} +app_update {} ...",
        steamcmd.display(),
        app_id
    );
    let status = std::process::Command::new(&steamcmd)
        .arg("+force_install_dir")
        .arg(&dir)
        .args([
            "+login",
            "anonymous",
            "+app_update",
            app_id,
            "validate",
            "+quit",
        ])
        .status()
        .context("no se pudo ejecutar steamcmd")?;
    if !status.success() {
        bail!("steamcmd terminó con {status}");
    }
    ui::ok("Archivos del servidor actualizados");
    Ok(())
}

fn format_since(started_at: &str) -> String {
    let Ok(started) = DateTime::parse_from_rfc3339(started_at) else {
        return started_at.to_string();
    };
    let elapsed = Utc::now().signed_duration_since(started.with_timezone(&Utc));
    let seconds = elapsed.num_seconds().max(0);
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_examples() {
        assert_eq!(slugify("Mi Servidor 2"), "mi_servidor_2");
        assert_eq!(slugify("  Valheim -- Épico!! "), "valheim_epico");
        assert_eq!(slugify("___"), "");
    }

    #[test]
    fn name_validation() {
        assert!(validate_name("Servidor").is_ok());
        assert!(validate_name("ab").is_err());
        assert!(validate_name("mal/nombre").is_err());
        assert!(validate_name(&"x".repeat(41)).is_err());
    }

    #[test]
    fn creates_server_and_rejects_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            servers_dir: dir.path().to_path_buf(),
        };
        let args = || CreateArgs {
            game: Some("valheim".into()),
            name: Some("Mi Valheim".into()),
            port: Some(2456),
            players: Some(10),
            ram: Some(2048),
            password: Some("clave".into()),
            command: None,
            no_input: true,
        };
        create(&paths, args()).unwrap();
        assert!(paths.server_dir("mi_valheim").join("start.sh").is_file());
        assert!(create(&paths, args()).is_err());
        let servers = config::load_all(&paths.servers_dir).unwrap();
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].game_name, "Valheim");
    }

    #[test]
    fn custom_requires_command() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            servers_dir: dir.path().to_path_buf(),
        };
        let args = CreateArgs {
            game: Some("custom".into()),
            name: Some("Custom".into()),
            port: None,
            players: None,
            ram: None,
            password: None,
            command: None,
            no_input: true,
        };
        assert!(create(&paths, args).is_err());
    }
}
