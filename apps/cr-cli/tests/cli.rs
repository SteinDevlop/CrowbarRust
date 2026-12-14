use cr_cli::console::run as console_run;
use cr_cli::versions::run as versions_run;

#[test]
fn cli_versions_lists_supported_mdl_versions() {
    let result = versions_run();
    assert!(result.is_ok());
}

#[test]
fn cli_console_returns_unavailable() {
    let result = console_run();
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.to_string().contains("not available"));
}

#[test]
fn cli_main_dispatches_decompile_folder() {
    let out_dir = std::env::temp_dir().join("cr_cli_test_decompile_out");
    let _ = std::fs::remove_dir_all(&out_dir);

    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args([
            "decompile",
            "folder",
            "nonexistent_folder",
            out_dir.to_str().unwrap(),
        ])
        .status()
        .expect("cr-cli binary must run");

    assert!(status.success());
}

#[test]
fn cli_main_rejects_unknown_command() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["no_such_command"])
        .status()
        .expect("cr-cli binary must run");

    assert!(!status.success());
}

#[test]
fn cli_compile_requires_existing_game_dir() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["compile", "nonexistent_game_dir", "model.qc"])
        .status()
        .expect("cr-cli binary must run");

    // Carpeta de juego inexistente: no hay studiomdl, debe fallar
    assert!(!status.success());
}

#[test]
fn cli_view_requires_existing_game_dir() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["view", "nonexistent_game_dir", "model.mdl"])
        .status()
        .expect("cr-cli binary must run");

    assert!(!status.success());
}

#[test]
fn cli_launch_requires_existing_game_dir() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["launch", "nonexistent_game_dir"])
        .status()
        .expect("cr-cli binary must run");

    assert!(!status.success());
}

fn write_synthetic_mdl(path: &std::path::Path) {
    let mut data = vec![0u8; 700];
    data[0..4].copy_from_slice(b"IDST"); // magic
    data[4..8].copy_from_slice(&44i32.to_le_bytes()); // version
    data[8..12].copy_from_slice(&12345i32.to_le_bytes()); // checksum
    data[12..22].copy_from_slice(b"test_model"); // name (64 bytes) @ 12
    std::fs::write(path, &data).unwrap();
}

#[test]
fn cli_inspect_shows_header_info() {
    let mdl_path = std::env::temp_dir().join("cr_cli_inspect_test.mdl");
    write_synthetic_mdl(&mdl_path);

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["inspect", mdl_path.to_str().unwrap()])
        .output()
        .expect("cr-cli binary must run");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test_model"));
    assert!(stdout.contains("44"));
    assert!(stdout.contains("12345"));
}

#[test]
fn cli_inspect_rejects_missing_file() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["inspect", "nonexistent.mdl"])
        .status()
        .expect("cr-cli binary must run");

    assert!(!status.success());
}

#[test]
fn cli_inspect_json_emits_summary() {
    let mdl_path = std::env::temp_dir().join("cr_cli_inspect_json_test.mdl");
    write_synthetic_mdl(&mdl_path);

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cr-cli"))
        .args(["inspect", mdl_path.to_str().unwrap(), "--json"])
        .output()
        .expect("cr-cli binary must run");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["name"], "test_model");
    assert_eq!(json["version"], 44);
    assert_eq!(json["checksum"], 12345);
    assert_eq!(json["bones"], 0);
    assert!(json["triangles_per_lod"].is_array());
}
