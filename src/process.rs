//! Background process management with PID files.

use std::fs::OpenOptions;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::Server;
use crate::ui;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PidFile {
    pub pid: u32,
    pub started_at: String,
}

#[derive(Debug)]
pub enum Status {
    Running(PidFile),
    /// A PID file exists but the process is gone.
    Stale,
    Stopped,
}

impl Status {
    pub fn label(&self) -> &'static str {
        match self {
            Status::Running(_) => "running",
            Status::Stale => "stale",
            Status::Stopped => "stopped",
        }
    }
}

pub fn pid_file(dir: &Path) -> PathBuf {
    dir.join("server.pid")
}

pub fn read_pid(dir: &Path) -> Option<PidFile> {
    let text = std::fs::read_to_string(pid_file(dir)).ok()?;
    serde_json::from_str(&text).ok()
}

#[cfg(unix)]
pub fn is_alive(pid: u32) -> bool {
    use nix::sys::signal::kill;
    use nix::unistd::Pid;

    kill(Pid::from_raw(pid as i32), None).is_ok()
}

#[cfg(windows)]
pub fn is_alive(pid: u32) -> bool {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output();
    match output {
        Ok(output) => String::from_utf8_lossy(&output.stdout).contains(&pid.to_string()),
        Err(_) => false,
    }
}

#[cfg(not(any(unix, windows)))]
pub fn is_alive(_pid: u32) -> bool {
    false
}

pub fn status(dir: &Path) -> Status {
    match read_pid(dir) {
        Some(pid) if is_alive(pid.pid) => Status::Running(pid),
        Some(_) => Status::Stale,
        None => Status::Stopped,
    }
}

pub fn port_in_use(port: u16) -> bool {
    TcpListener::bind(("0.0.0.0", port)).is_err()
}

/// Start the generated script detached from the terminal.
pub fn start(server: &Server, dir: &Path) -> Result<()> {
    if let Status::Running(pid) = status(dir) {
        anyhow::bail!("{} ya está corriendo (pid {})", server.name, pid.pid);
    }

    if port_in_use(server.port) {
        ui::warn(&format!(
            "el puerto {} parece ocupado; el servidor podría no arrancar",
            server.port
        ));
    }

    let logs = dir.join("logs");
    std::fs::create_dir_all(&logs)?;
    let log_path = logs.join("server.log");
    let stdout = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .with_context(|| format!("no se pudo abrir {}", log_path.display()))?;
    let stderr = stdout.try_clone()?;

    #[cfg(unix)]
    let mut command = {
        use std::os::unix::process::CommandExt;

        let mut command = Command::new("bash");
        command.arg(dir.join("start.sh"));
        // New process group: the server survives the terminal closing.
        command.process_group(0);
        command
    };

    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;

        let mut command = Command::new("cmd");
        command.args(["/C", &dir.join("start.bat").to_string_lossy()]);
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP
        command.creation_flags(0x0000_0008 | 0x0000_0200);
        command
    };

    #[cfg(not(any(unix, windows)))]
    let mut command = Command::new("sh");

    let child = command
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()
        .context("no se pudo lanzar el servidor")?;
    let pid = child.id();

    let pid_info = PidFile {
        pid,
        started_at: chrono::Utc::now().to_rfc3339(),
    };
    std::fs::write(pid_file(dir), serde_json::to_string_pretty(&pid_info)?)?;

    // Give the process a moment: most bad commands die immediately.
    std::thread::sleep(Duration::from_millis(400));
    if !is_alive(pid) {
        let _ = std::fs::remove_file(pid_file(dir));
        anyhow::bail!(
            "el servidor terminó inmediatamente; revisa {}",
            log_path.display()
        );
    }

    ui::ok(&format!("Servidor iniciado (pid {pid})"));
    ui::info(&format!("Log: {}", log_path.display()));
    Ok(())
}

pub fn stop(dir: &Path, timeout: Duration) -> Result<()> {
    let Some(pid_info) = read_pid(dir) else {
        anyhow::bail!("no hay ningún servidor corriendo (falta el archivo de PID)");
    };
    if !is_alive(pid_info.pid) {
        let _ = std::fs::remove_file(pid_file(dir));
        anyhow::bail!(
            "el proceso {} ya no está vivo (PID obsoleto eliminado)",
            pid_info.pid
        );
    }

    #[cfg(unix)]
    {
        use nix::sys::signal::{Signal, kill};
        use nix::unistd::Pid;

        let pid = Pid::from_raw(pid_info.pid as i32);
        kill(pid, Signal::SIGTERM).context("no se pudo enviar SIGTERM")?;
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if !is_alive(pid_info.pid) {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        if is_alive(pid_info.pid) {
            ui::warn("no terminó a tiempo; enviando SIGKILL");
            let _ = kill(pid, Signal::SIGKILL);
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    #[cfg(windows)]
    {
        let _ = timeout;
        Command::new("taskkill")
            .args(["/PID", &pid_info.pid.to_string(), "/T", "/F"])
            .status()
            .context("no se pudo ejecutar taskkill")?;
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = timeout;
    }

    let _ = std::fs::remove_file(pid_file(dir));
    ui::ok(&format!("Servidor detenido (pid {})", pid_info.pid));
    Ok(())
}

pub fn print_logs(dir: &Path, lines: usize) -> Result<()> {
    let path = dir.join("logs").join("server.log");
    if !path.exists() {
        println!("  (todavía no hay log)");
        return Ok(());
    }
    let content = std::fs::read_to_string(&path)?;
    let all: Vec<&str> = content.lines().collect();
    let start = all.len().saturating_sub(lines);
    for line in &all[start..] {
        println!("{line}");
    }
    Ok(())
}

/// `tail -f` equivalent that also survives log rotation.
pub fn follow_logs(dir: &Path) -> Result<()> {
    use std::io::{Read, Seek, SeekFrom, Write};

    let path = dir.join("logs").join("server.log");
    let mut offset = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    loop {
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.len() < offset {
                offset = 0; // truncated or rotated
            }
            if meta.len() > offset {
                let mut file = std::fs::File::open(&path)?;
                file.seek(SeekFrom::Start(offset))?;
                let mut buffer = String::new();
                file.read_to_string(&mut buffer)?;
                print!("{buffer}");
                std::io::stdout().flush()?;
                offset = meta.len();
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pid_file_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let pid = PidFile {
            pid: std::process::id(),
            started_at: "2026-12-06T00:00:00Z".into(),
        };
        std::fs::write(pid_file(dir.path()), serde_json::to_string(&pid).unwrap()).unwrap();
        let loaded = read_pid(dir.path()).unwrap();
        assert_eq!(loaded.pid, pid.pid);
    }

    #[test]
    fn current_process_is_alive() {
        assert!(is_alive(std::process::id()));
    }
}
