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
