//! Where servers live: CLI flag, environment variable or `~/servers`.

use std::path::PathBuf;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Paths {
    pub servers_dir: PathBuf,
}

impl Paths {
    /// Precedence: `--servers-dir` > `GSM_SERVERS_DIR` > `~/servers`.
    pub fn resolve(cli_override: Option<PathBuf>) -> Result<Self> {
        let dir = if let Some(dir) = cli_override {
            dir
        } else if let Some(dir) = std::env::var_os("GSM_SERVERS_DIR") {
            PathBuf::from(dir)
        } else {
            let home = dirs::home_dir().context("no se pudo determinar el directorio home")?;
            home.join("servers")
        };
        Ok(Self { servers_dir: dir })
    }

    pub fn ensure(&self) -> Result<()> {
        std::fs::create_dir_all(&self.servers_dir)
            .with_context(|| format!("no se pudo crear {}", self.servers_dir.display()))?;
        Ok(())
    }

    pub fn server_dir(&self, id: &str) -> PathBuf {
        self.servers_dir.join(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_override_wins() {
        let paths = Paths::resolve(Some(PathBuf::from("/tmp/gsm-test"))).unwrap();
        assert_eq!(paths.server_dir("abc"), PathBuf::from("/tmp/gsm-test/abc"));
    }
}
