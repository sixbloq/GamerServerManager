#!/usr/bin/env python3
"""
╔══════════════════════════════════════════╗
║       GAME SERVER MANAGER v1.0           ║
║   Gestión multiplataforma de servidores  ║
╚══════════════════════════════════════════╝
"""

import os
import sys
import platform
import subprocess
import shutil
import json
import re
from pathlib import Path
from datetime import datetime

# ─── COLORES ANSI ───────────────────────────────────────────────────────────
class Colors:
    RESET   = "\033[0m"
    BOLD    = "\033[1m"
    RED     = "\033[91m"
    GREEN   = "\033[92m"
    YELLOW  = "\033[93m"
    BLUE    = "\033[94m"
    CYAN    = "\033[96m"
    MAGENTA = "\033[95m"
    WHITE   = "\033[97m"
    DIM     = "\033[2m"

def c(color, text):
    return f"{color}{text}{Colors.RESET}"

def banner():
    print(c(Colors.CYAN, """
  ██████╗ ███████╗███╗   ███╗      ███████╗███████╗██████╗ ██╗   ██╗███████╗██████╗ 
 ██╔════╝ ██╔════╝████╗ ████║      ██╔════╝██╔════╝██╔══██╗██║   ██║██╔════╝██╔══██╗
 ██║  ███╗███████╗██╔████╔██║      ███████╗█████╗  ██████╔╝██║   ██║█████╗  ██████╔╝
 ██║   ██║╚════██║██║╚██╔╝██║      ╚════██║██╔══╝  ██╔══██╗╚██╗ ██╔╝██╔══╝  ██╔══██╗
 ╚██████╔╝███████║██║ ╚═╝ ██║      ███████║███████╗██║  ██║ ╚████╔╝ ███████╗██║  ██║
  ╚═════╝ ╚══════╝╚═╝     ╚═╝      ╚══════╝╚══════╝╚═╝  ╚═╝  ╚═══╝  ╚══════╝╚═╝  ╚═╝
    """))
    print(c(Colors.DIM, "                   Gestión de Servidores de Juegos — v1.0\n"))

# ─── DETECCIÓN DE SISTEMA ───────────────────────────────────────────────────
class SystemInfo:
    def __init__(self):
        self.os_name    = platform.system()          # 'Windows', 'Linux', 'Darwin'
        self.os_version = platform.version()
        self.arch       = platform.machine()
        self.python_ver = platform.python_version()
        self.is_windows = self.os_name == "Windows"
        self.is_linux   = self.os_name == "Linux"
        self.is_mac     = self.os_name == "Darwin"

    def display(self):
        icon = "🪟" if self.is_windows else ("🐧" if self.is_linux else "🍎")
        print(c(Colors.BOLD, f"\n  {icon}  Sistema detectado"))
        print(f"  {'─'*40}")
        print(f"  {c(Colors.CYAN,'OS')}         {self.os_name} {self.arch}")
        print(f"  {c(Colors.CYAN,'Versión')}    {self.os_version[:50]}...")
        print(f"  {c(Colors.CYAN,'Python')}     {self.python_ver}")
        print()

# ─── CATÁLOGO DE JUEGOS ─────────────────────────────────────────────────────
GAMES = {
    "1": {
        "name": "Minecraft Java",
        "id": "minecraft_java",
        "requires": ["java"],
        "default_port": 25565,
        "ram_min": 1024,
        "launch_cmd": "java -Xmx{ram}M -Xms512M -jar server.jar nogui",
        "files_needed": ["server.jar"],
        "description": "Servidor vanilla de Minecraft Java Edition",
        "setup_notes": "Descarga server.jar desde minecraft.net/download/server",
    },
    "2": {
        "name": "Minecraft Bedrock",
        "id": "minecraft_bedrock",
        "requires": [],
        "default_port": 19132,
        "ram_min": 512,
        "launch_cmd": "{bedrock_exe}",
        "files_needed": ["bedbedrock_server"],
        "description": "Servidor oficial de Minecraft Bedrock",
        "setup_notes": "Descarga desde minecraft.net/download/server/bedrock",
    },
    "3": {
        "name": "Terraria",
        "id": "terraria",
        "requires": [],
        "default_port": 7777,
        "ram_min": 512,
        "launch_cmd": "TerrariaServer -config serverconfig.txt",
        "files_needed": ["TerrariaServer"],
        "description": "Servidor dedicado de Terraria",
        "setup_notes": "Instala via Steam o descarga TShock para más opciones",
    },
    "4": {
        "name": "Valheim",
        "id": "valheim",
        "requires": ["steamcmd"],
        "default_port": 2456,
        "ram_min": 2048,
        "launch_cmd": "./valheim_server.x86_64 -name \"{name}\" -port {port} -world \"{name}\" -password \"{password}\"",
        "files_needed": ["valheim_server.x86_64"],
        "description": "Servidor dedicado de Valheim",
        "setup_notes": "Requiere SteamCMD para descarga",
    },
    "5": {
        "name": "CS2 / CS:GO",
        "id": "cs2",
        "requires": ["steamcmd"],
        "default_port": 27015,
        "ram_min": 2048,
        "launch_cmd": "./cs2 -dedicated +map de_dust2 +maxplayers {max_players}",
        "files_needed": ["cs2"],
        "description": "Servidor dedicado de Counter-Strike 2",
        "setup_notes": "Requiere SteamCMD y cuenta de Steam",
    },
    "6": {
        "name": "Palworld",
        "id": "palworld",
        "requires": ["steamcmd"],
        "default_port": 8211,
        "ram_min": 16384,
        "launch_cmd": "./PalServer.sh -useperfthreads -NoAsyncLoadingThread -UseMultithreadForDS",
        "files_needed": ["PalServer.sh"],
        "description": "Servidor dedicado de Palworld",
        "setup_notes": "Requiere al menos 16GB RAM, SteamCMD para instalación",
    },
    "7": {
        "name": "Rust",
        "id": "rust",
        "requires": ["steamcmd"],
        "default_port": 28015,
        "ram_min": 8192,
        "launch_cmd": "./RustDedicated -batchmode +server.port {port} +server.maxplayers {max_players} +server.hostname \"{name}\"",
        "files_needed": ["RustDedicated"],
        "description": "Servidor dedicado de Rust",
        "setup_notes": "Requiere SteamCMD, consume muchos recursos",
    },
    "8": {
        "name": "Personalizado",
        "id": "custom",
        "requires": [],
        "default_port": 25000,
        "ram_min": 512,
        "launch_cmd": "{custom_cmd}",
        "files_needed": [],
        "description": "Configura tu propio servidor personalizado",
        "setup_notes": "Especifica el comando de lanzamiento manualmente",
    },
}

# ─── VERIFICACIÓN DE DEPENDENCIAS ───────────────────────────────────────────
DEPENDENCY_CHECKS = {
    "java": {
        "check_cmd": ["java", "-version"],
        "install_hint_windows": "Descarga Java desde https://adoptium.net",
        "install_hint_linux":   "sudo apt install default-jre  /  sudo dnf install java-latest-openjdk",
        "install_hint_mac":     "brew install openjdk  /  https://adoptium.net",
    },
    "steamcmd": {
        "check_cmd": None,
        "check_path_windows": ["C:/steamcmd/steamcmd.exe", "steamcmd/steamcmd.exe"],
        "check_path_linux":   ["/usr/games/steamcmd", "~/steamcmd/steamcmd.sh"],
        "install_hint_windows": "Descarga SteamCMD desde https://developer.valvesoftware.com/wiki/SteamCMD",
        "install_hint_linux":   "sudo apt install steamcmd  /  o descarga desde developer.valvesoftware.com",
        "install_hint_mac":     "brew install steamcmd",
    },
    "screen": {
        "check_cmd": ["screen", "--version"],
        "install_hint_linux": "sudo apt install screen",
        "install_hint_mac":   "brew install screen",
    },
}

def check_dependency(dep_name, sys_info):
    dep = DEPENDENCY_CHECKS.get(dep_name, {})
    found = False

    if dep.get("check_cmd"):
        try:
            result = subprocess.run(
                dep["check_cmd"],
                capture_output=True, text=True, timeout=5
            )
            found = result.returncode == 0 or result.returncode == 1
        except (FileNotFoundError, subprocess.TimeoutExpired):
            found = False
    elif sys_info.is_windows and dep.get("check_path_windows"):
        for p in dep["check_path_windows"]:
            if Path(p).exists():
                found = True
                break
    elif sys_info.is_linux and dep.get("check_path_linux"):
        for p in dep["check_path_linux"]:
            if Path(os.path.expanduser(p)).exists():
                found = True
                break

    return found

def run_system_checks(sys_info, game_info):
    print(c(Colors.BOLD, "\n  🔍  Verificando requisitos del sistema"))
    print(f"  {'─'*40}")

    all_ok = True
    checks = [
        ("Python 3.8+", sys.version_info >= (3, 8), "Actualiza Python desde python.org"),
        ("Espacio en disco (≥1GB)", check_disk_space(1), "Libera espacio en disco"),
    ]

    # Dependencias del juego
    for dep in game_info.get("requires", []):
        found = check_dependency(dep, sys_info)
        hint_key = f"install_hint_{'windows' if sys_info.is_windows else ('linux' if sys_info.is_linux else 'mac')}"
        hint = DEPENDENCY_CHECKS.get(dep, {}).get(hint_key, "Ver documentación oficial")
        checks.append((f"Dependencia: {dep}", found, hint))

    # screen en Linux (para mantener servidor en segundo plano)
    if sys_info.is_linux:
        found = check_dependency("screen", sys_info)
        checks.append(("screen (background)", found,
                        DEPENDENCY_CHECKS["screen"]["install_hint_linux"]))

    for label, ok, hint in checks:
        if ok:
            print(f"  {c(Colors.GREEN,'✓')}  {label}")
        else:
            print(f"  {c(Colors.YELLOW,'!')}  {label}  {c(Colors.DIM, '← ' + hint)}")
            all_ok = False

    if all_ok:
        print(f"\n  {c(Colors.GREEN, '✓ Todo listo para crear el servidor')}")
    else:
        print(f"\n  {c(Colors.YELLOW, '⚠  Algunos requisitos están ausentes. El servidor puede no funcionar.')}")
        print(f"  {c(Colors.DIM,     '   Instálalos y vuelve a ejecutar, o continúa bajo tu responsabilidad.')}")

    return all_ok

def check_disk_space(min_gb):
    try:
        total, used, free = shutil.disk_usage("/")
        return (free // (2**30)) >= min_gb
    except Exception:
        return True  # asumir ok si no podemos verificar

# ─── DIRECTORIO DE SERVIDORES ───────────────────────────────────────────────
def get_servers_base_dir(sys_info):
    if sys_info.is_windows:
        desktop = Path(os.path.join(os.path.expanduser("~"), "Desktop"))
        if not desktop.exists():
            desktop = Path(os.path.expanduser("~"))
        return desktop / "GameServers"
    else:
        return Path(os.path.expanduser("~")) / "servers"

def get_server_dir(base_dir, server_id):
    return base_dir / server_id

# ─── GENERACIÓN DE SCRIPTS ──────────────────────────────────────────────────
def generate_windows_batch(server_config, server_dir):
    game   = server_config["game"]
    name   = server_config["name"]
    port   = server_config["port"]
    ram    = server_config["ram"]
    players= server_config["max_players"]

    cmd = game["launch_cmd"].format(
        name=name, port=port, ram=ram,
        max_players=players, password="changeme",
        bedrock_exe="bedrock_server.exe", custom_cmd="echo Configura tu comando"
    )

    bat = f"""@echo off
title {name} - Game Server
color 0A
echo.
echo  ╔══════════════════════════════════╗
echo  ║  Servidor: {name:<22}║
echo  ║  Juego:    {game['name']:<22}║
echo  ║  Puerto:   {str(port):<22}║
echo  ║  Jugadores:{str(players):<22}║
echo  ╚══════════════════════════════════╝
echo.
echo  Iniciando servidor...
echo.
cd /d "%~dp0"

:start
{cmd}

echo.
echo  [!] El servidor se detuvo.
choice /C YN /M "¿Reiniciar servidor?"
if errorlevel 2 goto end
if errorlevel 1 goto start

:end
echo  Hasta luego!
pause
"""
    return bat

def generate_linux_bash(server_config, server_dir):
    game    = server_config["game"]
    name    = server_config["name"]
    port    = server_config["port"]
    ram     = server_config["ram"]
    players = server_config["max_players"]
    srv_id  = server_config["id"]

    cmd = game["launch_cmd"].format(
        name=name, port=port, ram=ram,
        max_players=players, password="changeme",
        bedrock_exe="./bedrock_server", custom_cmd="echo Configura tu comando"
    )

    bash = f"""#!/bin/bash
# ═══════════════════════════════════════════════
#  Servidor: {name}
#  Juego:    {game['name']}
#  Puerto:   {port}
#  Jugadores:{players}
#  Creado:   {datetime.now().strftime('%Y-%m-%d %H:%M')}
# ═══════════════════════════════════════════════

SERVER_NAME="{name}"
SERVER_DIR="$(cd "$(dirname "$0")" && pwd)"
SCREEN_SESSION="gsrv_{srv_id}"
LOG_FILE="$SERVER_DIR/server.log"

cd "$SERVER_DIR"

case "$1" in
  start)
    if screen -list | grep -q "$SCREEN_SESSION"; then
      echo "[!] El servidor ya está corriendo."
      exit 1
    fi
    echo "[+] Iniciando $SERVER_NAME..."
    screen -dmS "$SCREEN_SESSION" bash -c '{cmd} 2>&1 | tee -a "$LOG_FILE"'
    sleep 1
    echo "[✓] Servidor iniciado en sesión: $SCREEN_SESSION"
    echo "    Usa: screen -r $SCREEN_SESSION  para ver la consola"
    ;;

  stop)
    if screen -list | grep -q "$SCREEN_SESSION"; then
      echo "[+] Deteniendo $SERVER_NAME..."
      screen -S "$SCREEN_SESSION" -X quit
      echo "[✓] Servidor detenido."
    else
      echo "[!] El servidor no está corriendo."
    fi
    ;;

  restart)
    $0 stop
    sleep 2
    $0 start
    ;;

  status)
    if screen -list | grep -q "$SCREEN_SESSION"; then
      echo "[✓] $SERVER_NAME está CORRIENDO (sesión: $SCREEN_SESSION)"
    else
      echo "[✗] $SERVER_NAME está DETENIDO"
    fi
    ;;

  console)
    if screen -list | grep -q "$SCREEN_SESSION"; then
      echo "[+] Conectando a la consola... (Ctrl+A, D para salir)"
      screen -r "$SCREEN_SESSION"
    else
      echo "[!] El servidor no está corriendo. Usa: $0 start"
    fi
    ;;

  log)
    if [ -f "$LOG_FILE" ]; then
      tail -f "$LOG_FILE"
    else
      echo "[!] No hay archivo de log todavía."
    fi
    ;;

  *)
    echo ""
    echo "  Uso: $0 {{start|stop|restart|status|console|log}}"
    echo ""
    echo "  start    → Inicia el servidor en segundo plano"
    echo "  stop     → Detiene el servidor"
    echo "  restart  → Reinicia el servidor"
    echo "  status   → Verifica si el servidor está corriendo"
    echo "  console  → Abre la consola del servidor"
    echo "  log      → Muestra el log en tiempo real"
    echo ""
    ;;
esac
"""
    return bash

def generate_config_json(server_config):
    cfg = server_config.copy()
    cfg.pop("game", None)
    cfg["game_name"] = server_config["game"]["name"]
    cfg["game_id"]   = server_config["game"]["id"]
    cfg["created_at"] = datetime.now().isoformat()
    return json.dumps(cfg, indent=2, ensure_ascii=False)

def generate_readme(server_config):
    game    = server_config["game"]
    name    = server_config["name"]
    port    = server_config["port"]
    players = server_config["max_players"]

    is_win = server_config.get("is_windows", False)
    start_cmd = f"start_server.bat" if is_win else f"./start_server.sh start"

    return f"""# {name} — Servidor de {game['name']}

## Información
| Campo      | Valor      |
|------------|------------|
| Juego      | {game['name']} |
| Puerto     | {port}     |
| Jugadores  | {players}  |
| RAM        | {server_config['ram']} MB |
| Creado     | {datetime.now().strftime('%Y-%m-%d')} |

## Cómo iniciar
```bash
{start_cmd}
```
{"## Comandos disponibles (Linux)\n```\n./start_server.sh start    # Iniciar\n./start_server.sh stop     # Detener\n./start_server.sh restart  # Reiniciar\n./start_server.sh status   # Estado\n./start_server.sh console  # Ver consola\n./start_server.sh log      # Ver logs\n```" if not is_win else ""}

## Notas de configuración
{game['setup_notes']}

## Archivos necesarios
{chr(10).join(f'- `{f}`' for f in game['files_needed']) if game['files_needed'] else '- Ninguno adicional requerido'}

---
*Generado con Game Server Manager v1.0*
"""

# ─── INPUTS INTERACTIVOS ────────────────────────────────────────────────────
def ask(prompt, default=None, validator=None):
    default_str = f" [{c(Colors.DIM, default)}]" if default else ""
    while True:
        try:
            val = input(f"  {c(Colors.CYAN,'›')} {prompt}{default_str}: ").strip()
        except (EOFError, KeyboardInterrupt):
            print("\n\n  Cancelado.")
            sys.exit(0)
        if not val and default is not None:
            return default
        if not val:
            print(f"  {c(Colors.RED,'✗')} Este campo es obligatorio.")
            continue
        if validator:
            ok, msg = validator(val)
            if not ok:
                print(f"  {c(Colors.RED,'✗')} {msg}")
                continue
        return val

def ask_int(prompt, default, min_val=1, max_val=99999):
    def validate(v):
        try:
            n = int(v)
            if min_val <= n <= max_val:
                return True, ""
            return False, f"Debe ser entre {min_val} y {max_val}"
        except ValueError:
            return False, "Ingresa un número válido"
    return int(ask(prompt, str(default), validate))

def slugify(text):
    text = text.lower().strip()
    text = re.sub(r'[^\w\s-]', '', text)
    text = re.sub(r'[\s_-]+', '_', text)
    return re.sub(r'^-+|-+$', '', text)

def validate_name(v):
    if len(v) < 3:
        return False, "El nombre debe tener al menos 3 caracteres"
    if len(v) > 40:
        return False, "El nombre no puede superar 40 caracteres"
    if re.search(r'[<>:"/\\|?*]', v):
        return False, "El nombre contiene caracteres no permitidos"
    return True, ""

# ─── FLUJO PRINCIPAL ────────────────────────────────────────────────────────
def select_game():
    print(c(Colors.BOLD, "\n  🎮  Selecciona el juego"))
    print(f"  {'─'*40}")
    for key, game in GAMES.items():
        print(f"  {c(Colors.CYAN, key+'.')}  {game['name']:<20}  {c(Colors.DIM, game['description'])}")
    print()

    def validate_game(v):
        if v in GAMES:
            return True, ""
        return False, f"Elige una opción entre 1 y {len(GAMES)}"

    choice = ask("Número de juego", validator=validate_game)
    return GAMES[choice]

def collect_server_info(game_info, sys_info):
    print(c(Colors.BOLD, f"\n  ⚙️   Configuración del servidor — {game_info['name']}"))
    print(f"  {'─'*40}")

    name       = ask("Nombre del servidor", validator=validate_name)
    max_players= ask_int("Capacidad máxima de jugadores", 10, min_val=1, max_val=500)
    port       = ask_int("Puerto", game_info["default_port"], min_val=1024, max_val=65535)
    ram        = ask_int("RAM asignada (MB)", game_info["ram_min"], min_val=256, max_val=32768)

    # Extra para juego personalizado
    custom_cmd = None
    if game_info["id"] == "custom":
        custom_cmd = ask("Comando de lanzamiento")

    # Password para algunos juegos
    password = "changeme"
    if game_info["id"] in ["valheim", "rust"]:
        password = ask("Contraseña del servidor", "changeme")

    return {
        "id":          slugify(name),
        "name":        name,
        "game":        game_info,
        "max_players": max_players,
        "port":        port,
        "ram":         ram,
        "password":    password,
        "custom_cmd":  custom_cmd,
        "is_windows":  sys_info.is_windows,
    }

def create_server_files(server_config, sys_info):
    base_dir   = get_servers_base_dir(sys_info)
    server_dir = get_server_dir(base_dir, server_config["id"])

    print(c(Colors.BOLD, "\n  📁  Creando archivos del servidor"))
    print(f"  {'─'*40}")
    print(f"  Ubicación: {c(Colors.CYAN, str(server_dir))}")

    server_dir.mkdir(parents=True, exist_ok=True)

    files_created = []

    # Script de inicio
    if sys_info.is_windows:
        script_path = server_dir / "start_server.bat"
        script_path.write_text(generate_windows_batch(server_config, server_dir), encoding="utf-8")
        files_created.append(("start_server.bat", "Script de inicio (Windows)"))

        # Shortcut hint (no podemos crear .lnk sin win32com, pero dejamos nota)
        shortcut_hint = server_dir / "ACCESO_DIRECTO.txt"
        shortcut_hint.write_text(
            f"Para crear acceso directo en escritorio:\n"
            f"1. Haz clic derecho en start_server.bat\n"
            f"2. 'Enviar a' > 'Escritorio (crear acceso directo)'\n\n"
            f"O arrastra start_server.bat al escritorio.\n",
            encoding="utf-8"
        )
        files_created.append(("ACCESO_DIRECTO.txt", "Instrucciones de acceso directo"))
    else:
        script_path = server_dir / "start_server.sh"
        script_path.write_text(generate_linux_bash(server_config, server_dir), encoding="utf-8")
        script_path.chmod(0o755)
        files_created.append(("start_server.sh", "Script de inicio (Linux/macOS)"))

    # config.json
    cfg_path = server_dir / "server_config.json"
    cfg_path.write_text(generate_config_json(server_config), encoding="utf-8")
    files_created.append(("server_config.json", "Configuración del servidor"))

    # README
    readme_path = server_dir / "README.md"
    readme_path.write_text(generate_readme(server_config), encoding="utf-8")
    files_created.append(("README.md", "Guía de uso"))

    # logs dir
    logs_dir = server_dir / "logs"
    logs_dir.mkdir(exist_ok=True)
    files_created.append(("logs/", "Directorio de logs"))

    # Registro global de servidores
    registry_path = base_dir / "servers_registry.json"
    registry = []
    if registry_path.exists():
        try:
            registry = json.loads(registry_path.read_text(encoding="utf-8"))
        except Exception:
            registry = []

    # Evitar duplicados
    registry = [s for s in registry if s.get("id") != server_config["id"]]
    registry.append({
        "id":         server_config["id"],
        "name":       server_config["name"],
        "game":       server_config["game"]["name"],
        "port":       server_config["port"],
        "max_players":server_config["max_players"],
        "directory":  str(server_dir),
        "created_at": datetime.now().isoformat(),
    })
    registry_path.write_text(json.dumps(registry, indent=2, ensure_ascii=False), encoding="utf-8")

    print()
    for filename, desc in files_created:
        print(f"  {c(Colors.GREEN,'✓')}  {filename:<28} {c(Colors.DIM, desc)}")

    return server_dir

def show_summary(server_config, server_dir, sys_info):
    game = server_config["game"]
    print(c(Colors.BOLD, "\n  🚀  Servidor creado exitosamente!"))
    print(f"  {'═'*44}")
    print(f"  {'Nombre':<15} {c(Colors.WHITE, server_config['name'])}")
    print(f"  {'Juego':<15} {c(Colors.WHITE, game['name'])}")
    print(f"  {'Puerto':<15} {c(Colors.WHITE, str(server_config['port']))}")
    print(f"  {'Jugadores':<15} {c(Colors.WHITE, str(server_config['max_players']))}")
    print(f"  {'RAM':<15} {c(Colors.WHITE, str(server_config['ram']) + ' MB')}")
    print(f"  {'Ubicación':<15} {c(Colors.CYAN, str(server_dir))}")
    print(f"  {'═'*44}")

    print(c(Colors.BOLD, "\n  📋  Próximos pasos:"))
    print()

    if game["files_needed"]:
        print(f"  {c(Colors.YELLOW,'1.')} Coloca estos archivos en la carpeta del servidor:")
        for f in game["files_needed"]:
            print(f"     {c(Colors.DIM,'→')} {f}")
        print(f"     {c(Colors.DIM, game['setup_notes'])}")
        print()

    if sys_info.is_windows:
        print(f"  {c(Colors.YELLOW,'2.')} Ejecuta {c(Colors.CYAN,'start_server.bat')} para iniciar el servidor")
        print(f"  {c(Colors.YELLOW,'3.')} Lee {c(Colors.CYAN,'ACCESO_DIRECTO.txt')} para crear un atajo en el escritorio")
    else:
        print(f"  {c(Colors.YELLOW,'2.')} Inicia el servidor con:")
        print(f"     {c(Colors.CYAN, f'cd {server_dir}')}")
        print(f"     {c(Colors.CYAN, './start_server.sh start')}")
        print(f"  {c(Colors.YELLOW,'3.')} Verifica el estado con: {c(Colors.CYAN,'./start_server.sh status')}")

    print()
    print(f"  {c(Colors.DIM, 'Para gestionar más servidores, vuelve a ejecutar este script.')}")

# ─── LISTADO DE SERVIDORES ───────────────────────────────────────────────────
def list_servers(sys_info):
    base_dir = get_servers_base_dir(sys_info)
    registry_path = base_dir / "servers_registry.json"

    if not registry_path.exists():
        print(f"\n  {c(Colors.YELLOW,'!')} No hay servidores creados todavía.")
        return

    try:
        servers = json.loads(registry_path.read_text(encoding="utf-8"))
    except Exception:
        print(f"\n  {c(Colors.RED,'✗')} Error al leer el registro de servidores.")
        return

    if not servers:
        print(f"\n  {c(Colors.YELLOW,'!')} No hay servidores registrados.")
        return

    print(c(Colors.BOLD, f"\n  📋  Servidores registrados ({len(servers)})"))
    print(f"  {'─'*60}")
    for s in servers:
        exists = Path(s.get("directory", "")).exists()
        status = c(Colors.GREEN, "✓") if exists else c(Colors.RED, "✗")
        created = s.get("created_at", "")[:10]
        print(f"  {status}  {s['name']:<20} {s['game']:<18} :{s['port']}  {c(Colors.DIM, created)}")
    print()

# ─── MENÚ PRINCIPAL ─────────────────────────────────────────────────────────
def main_menu():
    return ask(
        f"¿Qué deseas hacer?\n"
        f"  {c(Colors.CYAN,'1')} → Crear nuevo servidor\n"
        f"  {c(Colors.CYAN,'2')} → Listar servidores existentes\n"
        f"  {c(Colors.CYAN,'3')} → Salir\n  "
        f"{c(Colors.BOLD,'Opción')}",
        validator=lambda v: (True, "") if v in ["1","2","3"] else (False, "Elige 1, 2 o 3")
    )

# ─── MAIN ────────────────────────────────────────────────────────────────────
def main():
    # Habilitar ANSI en Windows
    if platform.system() == "Windows":
        os.system("color")
        try:
            import ctypes
            kernel32 = ctypes.windll.kernel32
            kernel32.SetConsoleMode(kernel32.GetStdHandle(-11), 7)
        except Exception:
            pass

    banner()

    sys_info = SystemInfo()
    sys_info.display()

    while True:
        choice = main_menu()

        if choice == "1":
            game_info  = select_game()
            checks_ok  = run_system_checks(sys_info, game_info)

            if not checks_ok:
                cont = ask(
                    f"{c(Colors.YELLOW,'¿Continuar de todas formas?')} (s/n)", "n",
                    validator=lambda v: (True,"") if v.lower() in ["s","n","si","sí","no"] else (False,"Responde s o n")
                )
                if cont.lower() not in ["s","si","sí"]:
                    print(f"\n  {c(Colors.DIM,'Volviendo al menú...')}\n")
                    continue

            server_config = collect_server_info(game_info, sys_info)
            server_dir    = create_server_files(server_config, sys_info)
            show_summary(server_config, server_dir, sys_info)

        elif choice == "2":
            list_servers(sys_info)

        elif choice == "3":
            print(c(Colors.DIM, "\n  Hasta luego! ✌\n"))
            sys.exit(0)

        print()

if __name__ == "__main__":
    main()