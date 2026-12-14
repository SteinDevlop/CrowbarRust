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
    let mut data = Vec::new();
    data.extend_from_slice(b"IDST"); // magic
    data.extend_from_slice(&44i32.to_le_bytes()); // version
    data.extend_from_slice(&12345i32.to_le_bytes()); // checksum
    let mut name = [0u8; 64];
    name[..10].copy_from_slice(b"test_model");
    data.extend_from_slice(&name); // name (64 bytes)
    data.extend_from_slice(&0i32.to_le_bytes()); // length @ 76
    data.extend_from_slice(&[0u8; 76]); // padding 80-151
    data.extend_from_slice(&0i32.to_le_bytes()); // flags @ 152
    data.extend_from_slice(&0i32.to_le_bytes()); // bone_count @ 156
    data.extend_from_slice(&0i32.to_le_bytes()); // bone_offset @ 160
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
