//! Persistent server configuration (`server.json`).

use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub game_id: String,
    pub game_name: String,
    pub port: u16,
    pub max_players: u32,
    pub ram_mb: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_command: Option<String>,
    pub created_at: String,
}

impl Server {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("no se pudo leer {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("JSON inválido en {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json + "\n")
            .with_context(|| format!("no se pudo escribir {}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
}

/// Read every `*/server.json` under `base`, ignoring broken entries.
pub fn load_all(base: &Path) -> Result<Vec<Server>> {
    let mut servers = Vec::new();
    if !base.exists() {
        return Ok(servers);
    }
    for entry in std::fs::read_dir(base)? {
        let entry = entry?;
        let path = entry.path().join("server.json");
        if path.is_file() {
            match Server::load(&path) {
                Ok(server) => servers.push(server),
                Err(error) => eprintln!("aviso: {error}"),
            }
        }
    }
    servers.sort_by_key(|server| server.name.to_lowercase());
    Ok(servers)
}

pub fn find(base: &Path, id: &str) -> Result<Server> {
    let path = base.join(id).join("server.json");
    if !path.is_file() {
        anyhow::bail!("no existe el servidor {id:?} en {}", base.display());
    }
    Server::load(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Server {
        Server {
            id: "demo".into(),
            name: "Demo".into(),
            game_id: "valheim".into(),
            game_name: "Valheim".into(),
            port: 2456,
            max_players: 10,
            ram_mb: 2048,
            password: Some("secreto".into()),
            custom_command: None,
            created_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn json_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.json");
        let server = sample();
        server.save(&path).unwrap();
        assert_eq!(Server::load(&path).unwrap(), server);
    }

    #[cfg(unix)]
    #[test]
    fn config_is_private() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.json");
        sample().save(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn load_all_scans_directories() {
        let dir = tempfile::tempdir().unwrap();
        let server_dir = dir.path().join("demo");
        std::fs::create_dir_all(&server_dir).unwrap();
        sample().save(&server_dir.join("server.json")).unwrap();
        let servers = load_all(dir.path()).unwrap();
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].name, "Demo");
    }
}
