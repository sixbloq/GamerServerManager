//! Command-line interface definitions and dispatch.

use std::path::PathBuf;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};

use crate::paths::Paths;
use crate::{catalog, doctor, server};

#[derive(Debug, Parser)]
#[command(
    name = "gsm",
    version,
    about = "Game Server Manager: crea y gestiona servidores dedicados de juegos",
    long_about = None
)]
pub struct Cli {
    /// Directorio donde se guardan los servidores (por defecto ~/servers)
    #[arg(long, global = true, value_name = "DIR")]
    pub servers_dir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Lista los juegos soportados
    Catalog,
    /// Crea un servidor nuevo (asistente interactivo si faltan datos)
    Create(CreateArgs),
    /// Lista los servidores existentes
    List,
    /// Muestra la información de un servidor
    Info {
        /// id del servidor
        id: String,
    },
    /// Arranca un servidor en segundo plano
    Start {
        /// id del servidor
        id: String,
    },
    /// Detiene un servidor
    Stop {
        /// id del servidor
        id: String,
        /// Segundos de espera antes de forzar (SIGKILL)
        #[arg(long, default_value_t = 10)]
        timeout: u64,
    },
    /// Reinicia un servidor
    Restart {
        /// id del servidor
        id: String,
    },
    /// Muestra el estado de un servidor (o de todos)
    Status {
        /// id del servidor
        id: Option<String>,
    },
    /// Muestra el log del servidor
    Logs {
        /// id del servidor
        id: String,
        /// Sigue el log en tiempo real
        #[arg(short, long)]
        follow: bool,
        /// Número de líneas a mostrar
        #[arg(short = 'n', long, default_value_t = 50)]
        lines: usize,
    },
    /// Borra un servidor y sus archivos
    Delete {
        /// id del servidor
        id: String,
        /// No pide confirmación
        #[arg(short, long)]
        yes: bool,
    },
    /// Descarga o actualiza los archivos del servidor con SteamCMD
    Install {
        /// id del servidor
        id: String,
    },
    /// Comprueba dependencias y entorno
    Doctor,
}

#[derive(Debug, Args)]
pub struct CreateArgs {
    /// id del juego (ver `gsm catalog`)
    pub game: Option<String>,
    /// Nombre visible del servidor
    #[arg(long)]
    pub name: Option<String>,
    /// Puerto (por defecto el del juego)
    #[arg(long)]
    pub port: Option<u16>,
    /// Jugadores máximos
    #[arg(long)]
    pub players: Option<u32>,
    /// RAM en MB
    #[arg(long)]
    pub ram: Option<u32>,
    /// Contraseña del servidor
    #[arg(long)]
    pub password: Option<String>,
    /// Comando de lanzamiento (obligatorio para el juego "custom")
    #[arg(long)]
    pub command: Option<String>,
    /// No hacer preguntas: usa valores por defecto y falla si falta algo imprescindible
    #[arg(long)]
    pub no_input: bool,
}

pub fn run(cli: Cli) -> Result<()> {
    let paths = Paths::resolve(cli.servers_dir)?;
    match cli.command {
        Command::Catalog => catalog::print_catalog(),
        Command::Create(args) => server::create(&paths, args)?,
        Command::List => server::list(&paths)?,
        Command::Info { id } => server::info(&paths, &id)?,
        Command::Start { id } => server::start(&paths, &id)?,
        Command::Stop { id, timeout } => server::stop(&paths, &id, timeout)?,
        Command::Restart { id } => server::restart(&paths, &id)?,
        Command::Status { id } => server::status(&paths, id.as_deref())?,
        Command::Logs { id, follow, lines } => server::logs(&paths, &id, follow, lines)?,
        Command::Delete { id, yes } => server::delete(&paths, &id, yes)?,
        Command::Install { id } => server::install(&paths, &id)?,
        Command::Doctor => doctor::run(&paths)?,
    }
    Ok(())
}
