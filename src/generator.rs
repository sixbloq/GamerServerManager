//! Generates the per-server start script and README.

use std::path::Path;

use anyhow::{Context, Result};

use crate::catalog;
use crate::config::Server;

/// Render the launch command, substituting the game template placeholders.
pub fn render_command(server: &Server) -> String {
    let template = if server.game_id == "custom" {
        server
            .custom_command
            .clone()
            .unwrap_or_else(|| "echo \"Configura el comando de lanzamiento\"".to_string())
    } else {
        catalog::find(&server.game_id)
            .map(|game| game.launch.to_string())
            .unwrap_or_else(|| server.custom_command.clone().unwrap_or_default())
    };

    let name = escape_double_quoted(&server.name);
    let password = escape_double_quoted(server.password.as_deref().unwrap_or("changeme"));

    template
        .replace("{name}", &name)
        .replace("{port}", &server.port.to_string())
        .replace("{players}", &server.max_players.to_string())
        .replace("{ram}", &server.ram_mb.to_string())
        .replace("{password}", &password)
}

fn escape_double_quoted(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`")
}

fn unix_script(server: &Server, command: &str) -> String {
    format!(
        "#!/usr/bin/env bash\n\
         # Generado por gsm (Game Server Manager)\n\
         set -euo pipefail\n\
         cd \"$(dirname \"$0\")\"\n\
         \n\
         # Servidor: {name}\n\
         # Juego:    {game}\n\
         # Puerto:   {port}\n\
         exec {command}\n",
        name = server.name,
        game = server.game_name,
        port = server.port,
        command = command,
    )
}

#[cfg(windows)]
fn windows_script(server: &Server, command: &str) -> String {
    format!(
        "@echo off\r\n\
         title {name} - Game Server\r\n\
         cd /d \"%~dp0\"\r\n\
         {command}\r\n\
         pause\r\n",
        name = server.name,
        command = command,
    )
}

fn server_readme(server: &Server) -> String {
    let game = catalog::find(&server.game_id);
    let files = game
        .map(|game| {
            if game.files_needed.is_empty() {
                "- Ninguno adicional requerido".to_string()
            } else {
                game.files_needed
                    .iter()
                    .map(|file| format!("- `{file}`"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        })
        .unwrap_or_else(|| "- Ninguno adicional requerido".to_string());
    let notes = game
        .map(|game| game.notes)
        .unwrap_or("Servidor personalizado");
    let password_note = if server.password.is_some() {
        "\n> La contraseña se guarda en `server.json` (permisos 600 en Linux). No compartas esta carpeta.\n"
    } else {
        ""
    };

    format!(
        "# {name} — Servidor de {game}\n\
         \n\
         ## Información\n\
         | Campo | Valor |\n\
         | --- | --- |\n\
         | Juego | {game} |\n\
         | Puerto | {port} |\n\
         | Jugadores | {players} |\n\
         | RAM | {ram} MB |\n\
         | Creado | {created} |\n\
         \n\
         ## Gestión con gsm\n\
         ```bash\n\
         gsm start {id}      # arrancar en segundo plano\n\
         gsm status {id}     # estado del proceso\n\
         gsm logs {id} -f    # ver el log en directo\n\
         gsm stop {id}       # detener\n\
         gsm restart {id}    # reiniciar\n\
         ```\n\
         \n\
         También puedes arrancarlo a mano con el script de la carpeta.\n\
         \n\
         ## Notas de configuración\n\
         {notes}\n\
         \n\
         ## Archivos necesarios\n\
         {files}\n\
         {password_note}\n\
         ---\n\
         *Generado con gsm (Game Server Manager)*\n",
        name = server.name,
        game = server.game_name,
        port = server.port,
        players = server.max_players,
        ram = server.ram_mb,
        created = &server.created_at[..10.min(server.created_at.len())],
        id = server.id,
        notes = notes,
        files = files,
    )
}

/// Write `start.sh`/`start.bat` and `README.md` into the server directory.
pub fn write_server_files(server: &Server, dir: &Path) -> Result<Vec<&'static str>> {
    let command = render_command(server);
    let mut created = Vec::new();

    #[cfg(windows)]
    {
        let script = dir.join("start.bat");
        std::fs::write(&script, windows_script(server, &command))
            .with_context(|| format!("no se pudo escribir {}", script.display()))?;
        created.push("start.bat");
    }

    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;

        let script = dir.join("start.sh");
        std::fs::write(&script, unix_script(server, &command))
            .with_context(|| format!("no se pudo escribir {}", script.display()))?;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))?;
        created.push("start.sh");
    }

    let readme = dir.join("README.md");
    std::fs::write(&readme, server_readme(server))
        .with_context(|| format!("no se pudo escribir {}", readme.display()))?;
    created.push("README.md");

    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(game_id: &str, custom: Option<&str>) -> Server {
        Server {
            id: "mi_servidor".into(),
            name: "Mi Servidor".into(),
            game_id: game_id.into(),
            game_name: "Valheim".into(),
            port: 2456,
            max_players: 10,
            ram_mb: 2048,
            password: Some("clave123".into()),
            custom_command: custom.map(str::to_string),
            created_at: "2026-12-06T10:00:00Z".into(),
        }
    }

    #[test]
    fn renders_placeholders() {
        let command = render_command(&sample("valheim", None));
        assert!(command.contains("-port 2456"));
        assert!(command.contains("-name \"Mi Servidor\""));
        assert!(command.contains("-password \"clave123\""));
        assert!(!command.contains('{'));
    }

    #[test]
    fn custom_command_is_used() {
        let command = render_command(&sample("custom", Some("sleep 60")));
        assert_eq!(command, "sleep 60");
    }

    #[test]
    fn password_is_escaped() {
        let mut server = sample("valheim", None);
        server.password = Some("a\"b$c".into());
        let command = render_command(&server);
        assert!(command.contains("a\\\"b\\$c"));
    }

    #[cfg(unix)]
    #[test]
    fn writes_executable_script_and_readme() {
        let dir = tempfile::tempdir().unwrap();
        let created = write_server_files(&sample("valheim", None), dir.path()).unwrap();
        assert!(created.contains(&"start.sh"));
        assert!(created.contains(&"README.md"));

        use std::os::unix::fs::PermissionsExt;
        let script = dir.path().join("start.sh");
        let mode = std::fs::metadata(&script).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111);
        let text = std::fs::read_to_string(&script).unwrap();
        assert!(text.contains("exec ./valheim_server.x86_64"));
        assert!(text.contains("Mi Servidor"));
    }
}
