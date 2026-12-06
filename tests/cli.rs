use std::path::Path;
use std::process::{Command, Output};

fn gsm(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gsm"))
        .arg("--servers-dir")
        .arg(dir)
        .args(args)
        .output()
        .expect("no se pudo ejecutar gsm")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

#[test]
fn catalog_lists_games() {
    let dir = tempfile::tempdir().unwrap();
    let output = gsm(dir.path(), &["catalog"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("minecraft-java"));
    assert!(text.contains("valheim"));
    assert!(text.contains("custom"));
}

#[test]
fn create_list_info_and_delete() {
    let dir = tempfile::tempdir().unwrap();

    let created = gsm(
        dir.path(),
        &["create", "valheim", "--name", "Test Server", "--no-input"],
    );
    assert!(created.status.success(), "{}", stderr(&created));

    let server_dir = dir.path().join("test_server");
    assert!(server_dir.join("server.json").is_file());
    assert!(server_dir.join("start.sh").is_file());
    assert!(server_dir.join("README.md").is_file());
    assert!(server_dir.join("logs").is_dir());

    let listed = gsm(dir.path(), &["list"]);
    assert!(listed.status.success());
    assert!(stdout(&listed).contains("test_server"));
    assert!(stdout(&listed).contains("Valheim"));

    let info = gsm(dir.path(), &["info", "test_server"]);
    assert!(info.status.success());
    assert!(stdout(&info).contains("Test Server"));

    let logs = gsm(dir.path(), &["logs", "test_server"]);
    assert!(logs.status.success());
    assert!(stdout(&logs).contains("todavía no hay log"));

    let deleted = gsm(dir.path(), &["delete", "test_server", "--yes"]);
    assert!(deleted.status.success(), "{}", stderr(&deleted));
    assert!(!server_dir.exists());
}

#[test]
fn duplicate_server_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let args = ["create", "terraria", "--name", "Duplicado", "--no-input"];
    assert!(gsm(dir.path(), &args).status.success());
    let second = gsm(dir.path(), &args);
    assert!(!second.status.success());
    assert!(stderr(&second).contains("ya existe"));
}

#[test]
fn invalid_port_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let output = gsm(
        dir.path(),
        &[
            "create",
            "terraria",
            "--name",
            "Puerto Malo",
            "--port",
            "80",
            "--no-input",
        ],
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("1024"));
}

#[test]
fn unknown_server_fails() {
    let dir = tempfile::tempdir().unwrap();
    let output = gsm(dir.path(), &["info", "no-existe"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("no existe"));
}

#[test]
fn doctor_runs() {
    let dir = tempfile::tempdir().unwrap();
    let output = gsm(dir.path(), &["doctor"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("Directorio de servidores"));
}

#[cfg(unix)]
#[test]
fn start_status_stop_lifecycle() {
    let dir = tempfile::tempdir().unwrap();

    let created = gsm(
        dir.path(),
        &[
            "create",
            "custom",
            "--name",
            "Sleeper",
            "--command",
            "sleep 60",
            "--no-input",
        ],
    );
    assert!(created.status.success(), "{}", stderr(&created));

    let started = gsm(dir.path(), &["start", "sleeper"]);
    assert!(started.status.success(), "{}", stderr(&started));

    let status = gsm(dir.path(), &["status", "sleeper"]);
    assert!(status.status.success());
    assert!(stdout(&status).contains("corriendo"));

    let stopped = gsm(dir.path(), &["stop", "sleeper", "--timeout", "5"]);
    assert!(stopped.status.success(), "{}", stderr(&stopped));

    let status = gsm(dir.path(), &["status", "sleeper"]);
    assert!(stdout(&status).contains("detenido"));
    assert!(!dir.path().join("sleeper").join("server.pid").exists());

    let deleted = gsm(dir.path(), &["delete", "sleeper", "--yes"]);
    assert!(deleted.status.success(), "{}", stderr(&deleted));
}
