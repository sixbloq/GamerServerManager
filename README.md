# GameServerManager (gsm)

**English** | [Español](README.es.md)

[![CI](https://github.com/sixbloq/GamerServerManager/actions/workflows/ci.yml/badge.svg)](https://github.com/sixbloq/GamerServerManager/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.85%2B-orange)
![Platforms](https://img.shields.io/badge/platform-linux%20%7C%20macos%20%7C%20windows-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-yellow.svg)](LICENSE)

A Rust CLI to create and manage dedicated game servers. It replaces the old
Python script with native process management (PID files and logs, no
`screen`/`tmux` dependency), a game catalogue, SteamCMD integration and
per-server configuration.

CLI messages are currently in Spanish; this documentation is bilingual.

## Features

- **Catalogue of 10 server types**: Minecraft Java/Bedrock, Terraria, Valheim,
  CS2, Palworld, Rust, Project Zomboid, 7 Days to Die and custom commands.
- **Guided creation**: an interactive wizard, or fully scriptable flags with
  `--no-input`.
- **Native lifecycle**: `start`, `stop` (SIGTERM, then SIGKILL after a timeout),
  `restart`, `status` and `logs -f`.
- **Background processes** detached from the terminal with PID tracking.
- **SteamCMD integration**: `gsm install <id>` downloads/updates server files.
- **Doctor**: checks Java, SteamCMD, disk space and directory permissions.
- **Safe config**: per-server `server.json` written with `0600` permissions.
- **Cross-platform code paths** (Linux is the tested platform; Windows/macOS
  paths are best effort).
- **24 tests**, `clippy` clean and `rustfmt` formatted.

## Supported games

| ID | Game | Default port | Min RAM | SteamCMD |
| --- | --- | --- | --- | --- |
| `minecraft-java` | Minecraft Java | 25565 | 1024 MB | — |
| `minecraft-bedrock` | Minecraft Bedrock | 19132 | 512 MB | — |
| `terraria` | Terraria | 7777 | 512 MB | — |
| `valheim` | Valheim | 2456 | 2048 MB | app 896660 |
| `cs2` | CS2 / CS:GO | 27015 | 2048 MB | manual |
| `palworld` | Palworld | 8211 | 16384 MB | app 2394010 |
| `rust` | Rust | 28015 | 8192 MB | app 258550 |
| `project-zomboid` | Project Zomboid | 16261 | 2048 MB | app 380870 |
| `7-days-to-die` | 7 Days to Die | 26900 | 4096 MB | app 294420 |
| `custom` | Custom command | 25000 | 512 MB | — |

## Requirements

- **Rust 1.85+** (edition 2024) to build.
- Optional at runtime: **Java** (Minecraft Java) and **SteamCMD** (Valheim,
  Rust, Palworld...).

## Build and install

```bash
git clone https://github.com/sixbloq/GamerServerManager.git
cd GamerServerManager
cargo build --release
install -m755 target/release/gsm ~/.local/bin/gsm
```

Or simply `cargo install --path .`.

## Quick start

```bash
gsm catalog
gsm create valheim --name "Valheim Épico"
gsm start valheim_epico
gsm status valheim_epico
gsm logs valheim_epico -f
gsm stop valheim_epico
```

Creating a server without flags opens the wizard:

```
== Servidor creado ==
  ✓  Valheim Épico  [Valheim]
  ·  ID: valheim_epico
  ·  Directorio: /home/user/servers/valheim_epico
  ·  Puerto: 2456 | Jugadores: 10 | RAM: 2048 MB
  ·  start.sh
  ·  README.md

  Arranca con:  gsm start valheim_epico
```

## Commands

| Command | Description |
| --- | --- |
| `gsm catalog` | List supported games |
| `gsm create [GAME]` | Create a server (wizard if options are missing) |
| `gsm list` | List servers with their state |
| `gsm info <id>` | Show server details |
| `gsm start <id>` | Start in the background |
| `gsm stop <id> [--timeout N]` | Stop it (SIGTERM, then SIGKILL) |
| `gsm restart <id>` | Restart it |
| `gsm status [id]` | Show process state |
| `gsm logs <id> [-n N] [-f]` | Show or follow the log |
| `gsm delete <id> [--yes]` | Delete the server and its files |
| `gsm install <id>` | Download/update files with SteamCMD |
| `gsm doctor` | Check dependencies and environment |

`create` options: `--name`, `--port`, `--players`, `--ram`, `--password`,
`--command` (custom game), `--no-input`.

### Scriptable example

```bash
gsm create custom --name "Mi Bot" \
  --command "./mi_bot --port 25000" \
  --port 25000 --ram 1024 --no-input
```

## Where things live

```
~/servers/<id>/
├── server.json      # configuration (chmod 600)
├── start.sh         # generated launcher
├── README.md        # per-server quick guide
├── logs/
│   └── server.log   # stdout/stderr of the process
└── server.pid       # PID + start time while it runs
```

The base directory is resolved with this precedence:

1. `--servers-dir <DIR>`
2. `GSM_SERVERS_DIR` environment variable
3. `~/servers`

## Security notes

- `server.json` contains the server password and is saved with `0600`
  permissions on Unix. Do not share server directories.
- The password is also embedded in the generated launcher and may appear in the
  game process arguments (visible with `ps`). Use a dedicated, low-value
  password for the game server.
- If the server listens on `0.0.0.0`, open only the required ports in your
  firewall.
- `gsm install` uses anonymous SteamCMD login; some games need a real account.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Project layout:

```
src/
├── main.rs        # entry point
├── cli.rs         # clap definitions and dispatch
├── catalog.rs     # game catalogue
├── config.rs      # server.json persistence
├── generator.rs   # launcher scripts and per-server README
├── process.rs     # PID files, start/stop, logs
├── server.rs      # create/list/info/delete/install operations
├── doctor.rs      # environment checks
├── paths.rs       # servers directory resolution
└── ui.rs          # colors and interactive prompts
tests/
└── cli.rs         # end-to-end tests of the binary
```

## Legacy Python version

`gameserver_manager.py` is the original script and is kept for reference. The
Rust implementation is the main one.

## Limitations

- Linux is the only platform with automated tests.
- `stop` targets the recorded PID: child processes of the game server are not
  killed as a tree on Unix (Windows uses `taskkill /T`).
- Ports in the catalogue are defaults; some games read the real port from their
  own config files (e.g. Minecraft `server.properties`).
- Steam app IDs may change; verify them with SteamDB before downloading.

## Legal notice

Use it only for servers you own or administer. Hosting games may be subject to
each game's EULA and terms.

## License

MIT. See [LICENSE](LICENSE).
