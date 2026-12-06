//! Static catalogue of supported games.

use crate::ui;

#[derive(Debug, Clone, Copy)]
pub struct Game {
    pub id: &'static str,
    pub name: &'static str,
    pub default_port: u16,
    pub min_ram_mb: u32,
    pub requires: &'static [&'static str],
    pub steam_app_id: Option<&'static str>,
    pub launch: &'static str,
    pub files_needed: &'static [&'static str],
    pub notes: &'static str,
}

impl Game {
    pub fn needs_password(&self) -> bool {
        matches!(self.id, "valheim" | "rust")
    }
}

pub const GAMES: &[Game] = &[
    Game {
        id: "minecraft-java",
        name: "Minecraft Java",
        default_port: 25565,
        min_ram_mb: 1024,
        requires: &["java"],
        steam_app_id: None,
        launch: "java -Xms512M -Xmx{ram}M -jar server.jar nogui",
        files_needed: &["server.jar"],
        notes: "Descarga server.jar desde minecraft.net/download/server y configura server.properties",
    },
    Game {
        id: "minecraft-bedrock",
        name: "Minecraft Bedrock",
        default_port: 19132,
        min_ram_mb: 512,
        requires: &[],
        steam_app_id: None,
        launch: "./bedrock_server",
        files_needed: &["bedrock_server"],
        notes: "Descarga el servidor desde minecraft.net/download/server/bedrock",
    },
    Game {
        id: "terraria",
        name: "Terraria",
        default_port: 7777,
        min_ram_mb: 512,
        requires: &[],
        steam_app_id: None,
        launch: "./TerrariaServer -config serverconfig.txt",
        files_needed: &["TerrariaServer"],
        notes: "Instala desde Steam o descarga TShock para más opciones",
    },
    Game {
        id: "valheim",
        name: "Valheim",
        default_port: 2456,
        min_ram_mb: 2048,
        requires: &["steamcmd"],
        steam_app_id: Some("896660"),
        launch: "./valheim_server.x86_64 -name \"{name}\" -port {port} -world \"{name}\" -password \"{password}\"",
        files_needed: &["valheim_server.x86_64"],
        notes: "Descarga con SteamCMD (app 896660)",
    },
    Game {
        id: "cs2",
        name: "CS2 / CS:GO",
        default_port: 27015,
        min_ram_mb: 2048,
        requires: &["steamcmd"],
        steam_app_id: None,
        launch: "./cs2 -dedicated +map de_dust2 +maxplayers {players}",
        files_needed: &["cs2"],
        notes: "Requiere SteamCMD y una cuenta de Steam para descargar el servidor",
    },
    Game {
        id: "palworld",
        name: "Palworld",
        default_port: 8211,
        min_ram_mb: 16384,
        requires: &["steamcmd"],
        steam_app_id: Some("2394010"),
        launch: "./PalServer.sh -port={port} -players={players} -useperfthreads -NoAsyncLoadingThread -UseMultithreadForDS",
        files_needed: &["PalServer.sh"],
        notes: "Necesita 16 GB de RAM o más; descarga con SteamCMD (app 2394010)",
    },
    Game {
        id: "rust",
        name: "Rust",
        default_port: 28015,
        min_ram_mb: 8192,
        requires: &["steamcmd"],
        steam_app_id: Some("258550"),
        launch: "./RustDedicated -batchmode +server.port {port} +server.maxplayers {players} +server.hostname \"{name}\"",
        files_needed: &["RustDedicated"],
        notes: "Requiere SteamCMD (app 258550) y consume muchos recursos",
    },
    Game {
        id: "project-zomboid",
        name: "Project Zomboid",
        default_port: 16261,
        min_ram_mb: 2048,
        requires: &["steamcmd"],
        steam_app_id: Some("380870"),
        launch: "bash start-server.sh -servername \"{name}\"",
        files_needed: &["start-server.sh"],
        notes: "Descarga con SteamCMD (app 380870); configura el puerto en servertest.ini",
    },
    Game {
        id: "7-days-to-die",
        name: "7 Days to Die",
        default_port: 26900,
        min_ram_mb: 4096,
        requires: &["steamcmd"],
        steam_app_id: Some("294420"),
        launch: "./7DaysToDieServer.x86_64 -configfile=serverconfig.xml -logfile logs/output.log -quit -batchmode -nographics -dedicated -ServerPort {port}",
        files_needed: &["7DaysToDieServer.x86_64"],
        notes: "Descarga con SteamCMD (app 294420)",
    },
    Game {
        id: "custom",
        name: "Personalizado",
        default_port: 25000,
        min_ram_mb: 512,
        requires: &[],
        steam_app_id: None,
        launch: "{command}",
        files_needed: &[],
        notes: "Especifica el comando de lanzamiento con --command",
    },
];

pub fn find(id: &str) -> Option<&'static Game> {
    GAMES.iter().find(|game| game.id == id)
}

pub fn print_catalog() {
    ui::header("Catálogo de juegos");
    println!(
        "  {:<16} {:<22} {:>6} {:>9}  DEPENDENCIAS",
        "ID", "JUEGO", "PUERTO", "RAM MIN"
    );
    for game in GAMES {
        let deps = if game.requires.is_empty() {
            "-".to_string()
        } else {
            game.requires.join(", ")
        };
        println!(
            "  {:<16} {:<22} {:>6} {:>7}MB  {}",
            game.id, game.name, game.default_port, game.min_ram_mb, deps
        );
    }
    println!("\n  Crea un servidor con: gsm create <id>");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_known_games() {
        assert_eq!(find("valheim").unwrap().name, "Valheim");
        assert!(find("no-existe").is_none());
    }

    #[test]
    fn ids_are_unique() {
        let mut ids: Vec<&str> = GAMES.iter().map(|game| game.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), GAMES.len());
    }

    #[test]
    fn templates_only_use_known_placeholders() {
        let known = [
            "{name}",
            "{port}",
            "{players}",
            "{ram}",
            "{password}",
            "{command}",
        ];
        for game in GAMES {
            let mut rest = game.launch.to_string();
            for placeholder in known {
                rest = rest.replace(placeholder, "");
            }
            assert!(
                !rest.contains('{'),
                "placeholder desconocido en {}: {rest}",
                game.id
            );
        }
    }
}
