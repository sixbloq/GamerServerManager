# GameServerManager (gsm)

**Español** | [English](README.md)

[![CI](https://github.com/sixbloq/GamerServerManager/actions/workflows/ci.yml/badge.svg)](https://github.com/sixbloq/GamerServerManager/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.85%2B-orange)
![Platforms](https://img.shields.io/badge/plataformas-linux%20%7C%20macos%20%7C%20windows-lightgrey)
[![License: MIT](https://img.shields.io/badge/licencia-MIT-yellow.svg)](LICENSE)

CLI en Rust para crear y gestionar servidores dedicados de juegos. Sustituye el
antiguo script de Python por una gestión nativa de procesos (PID y logs, sin
depender de `screen`/`tmux`), catálogo de juegos, integración con SteamCMD y
configuración por servidor.

La interfaz del CLI está en español; la documentación es bilingüe.

## Características

- **Catálogo de 10 tipos de servidor**: Minecraft Java/Bedrock, Terraria,
  Valheim, CS2, Palworld, Rust, Project Zomboid, 7 Days to Die y comandos
  personalizados.
- **Creación guiada**: asistente interactivo o flags totalmente scriptables con
  `--no-input`.
- **Ciclo de vida nativo**: `start`, `stop` (SIGTERM y SIGKILL tras el timeout),
  `restart`, `status` y `logs -f`.
- **Procesos en segundo plano** desacoplados de la terminal con seguimiento por
  PID.
- **Integración con SteamCMD**: `gsm install <id>` descarga/actualiza los
  archivos del servidor.
- **Doctor**: comprueba Java, SteamCMD, espacio en disco y permisos.
- **Config segura**: `server.json` por servidor con permisos `0600`.
- **Rutas multiplataforma** (Linux es la plataforma testeada; Windows/macOS es
  best effort).
- **24 tests**, `clippy` limpio y código formateado con `rustfmt`.

## Juegos soportados

| ID | Juego | Puerto por defecto | RAM mínima | SteamCMD |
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
| `custom` | Comando personalizado | 25000 | 512 MB | — |

## Requisitos

- **Rust 1.85+** (edition 2024) para compilar.
- Opcional en ejecución: **Java** (Minecraft Java) y **SteamCMD** (Valheim,
  Rust, Palworld...).

## Compilar e instalar

```bash
git clone https://github.com/sixbloq/GamerServerManager.git
cd GamerServerManager
cargo build --release
install -m755 target/release/gsm ~/.local/bin/gsm
```

O simplemente `cargo install --path .`.

## Inicio rápido

```bash
gsm catalog
gsm create valheim --name "Valheim Épico"
gsm start valheim_epico
gsm status valheim_epico
gsm logs valheim_epico -f
gsm stop valheim_epico
```

Crear un servidor sin flags abre el asistente:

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

## Comandos

| Comando | Descripción |
| --- | --- |
| `gsm catalog` | Lista los juegos soportados |
| `gsm create [JUEGO]` | Crea un servidor (asistente si faltan opciones) |
| `gsm list` | Lista los servidores con su estado |
| `gsm info <id>` | Muestra los detalles del servidor |
| `gsm start <id>` | Arranca en segundo plano |
| `gsm stop <id> [--timeout N]` | Detiene (SIGTERM y luego SIGKILL) |
| `gsm restart <id>` | Reinicia |
| `gsm status [id]` | Muestra el estado del proceso |
| `gsm logs <id> [-n N] [-f]` | Muestra o sigue el log |
| `gsm delete <id> [--yes]` | Borra el servidor y sus archivos |
| `gsm install <id>` | Descarga/actualiza con SteamCMD |
| `gsm doctor` | Comprueba dependencias y entorno |

Opciones de `create`: `--name`, `--port`, `--players`, `--ram`, `--password`,
`--command` (juego custom) y `--no-input`.

### Ejemplo scriptable

```bash
gsm create custom --name "Mi Bot" \
  --command "./mi_bot --port 25000" \
  --port 25000 --ram 1024 --no-input
```

## Dónde se guarda todo

```
~/servers/<id>/
├── server.json      # configuración (chmod 600)
├── start.sh         # lanzador generado
├── README.md        # guía rápida del servidor
├── logs/
│   └── server.log   # stdout/stderr del proceso
└── server.pid       # PID y hora de arranque mientras corre
```

El directorio base se resuelve por prioridad:

1. `--servers-dir <DIR>`
2. Variable de entorno `GSM_SERVERS_DIR`
3. `~/servers`

## Notas de seguridad

- `server.json` contiene la contraseña del servidor y se guarda con permisos
  `0600` en Unix. No compartas los directorios de servidores.
- La contraseña también queda en el lanzador generado y puede aparecer en los
  argumentos del proceso (visible con `ps`). Usa una contraseña dedicada y de
  poco valor para el servidor de juego.
- Si el servidor escucha en `0.0.0.0`, abre solo los puertos necesarios en tu
  firewall.
- `gsm install` usa login anónimo de SteamCMD; algunos juegos requieren una
  cuenta real.

## Desarrollo

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Estructura del proyecto:

```
src/
├── main.rs        # punto de entrada
├── cli.rs         # definiciones clap y despacho
├── catalog.rs     # catálogo de juegos
├── config.rs      # persistencia de server.json
├── generator.rs   # scripts de arranque y README por servidor
├── process.rs     # PID, start/stop y logs
├── server.rs      # operaciones create/list/info/delete/install
├── doctor.rs      # comprobaciones del entorno
├── paths.rs       # resolución del directorio de servidores
└── ui.rs          # colores y prompts interactivos
tests/
└── cli.rs         # tests end-to-end del binario
```

## Versión antigua en Python

`gameserver_manager.py` es el script original y se conserva como referencia. La
implementación en Rust es la principal.

## Limitaciones

- Linux es la única plataforma con tests automáticos.
- `stop` actúa sobre el PID registrado: en Unix no mata el árbol completo de
  procesos hijos (en Windows se usa `taskkill /T`).
- Los puertos del catálogo son orientativos; algunos juegos leen el puerto real
  de sus propios archivos de configuración (p. ej. `server.properties` de
  Minecraft).
- Los app IDs de Steam pueden cambiar; verifícalos en SteamDB antes de
  descargar.

## Aviso legal

Úsalo solo con servidores que te pertenezcan o administres. Alojar juegos puede
estar sujeto al EULA y a los términos de cada juego.

## Licencia

MIT. Ver [LICENSE](LICENSE).
