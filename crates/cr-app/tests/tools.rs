use cr_app::tools::{Engine, GameSetup, Settings, ThemeChoice, ToolCommand, ToolError, ToolRunner};

#[test]
fn engine_derives_and_displays() {
    assert_eq!(format!("{:?}", Engine::GoldSource), "GoldSource");
    assert_eq!(format!("{:?}", Engine::Source), "Source");
}

#[test]
fn game_setup_builds_with_all_fields() {
    let setup = GameSetup {
        name: "Half-Life 2".to_string(),
        engine: Engine::Source,
        game_dir: std::path::PathBuf::from("steamapps/common/Half-Life 2"),
        studiomdl: std::path::PathBuf::from("bin/studiomdl.exe"),
        model_viewer: Some(std::path::PathBuf::from("bin/hlmv.exe")),
        mapping_tool: Some(std::path::PathBuf::from("bin/Hammer.exe")),
        executable: Some(std::path::PathBuf::from("hl2.exe")),
        app_id: Some(220),
    };
    assert_eq!(setup.name, "Half-Life 2");
    assert_eq!(setup.engine, Engine::Source);
    assert_eq!(setup.app_id, Some(220));
}

#[test]
fn tool_command_builds_with_args_and_env() {
    let cmd = ToolCommand {
        program: std::path::PathBuf::from("studiomdl.exe"),
        args: vec![
            std::ffi::OsString::from("-game"),
            std::ffi::OsString::from("Steam Library/Garrys Mod"),
        ],
        working_dir: Some(std::path::PathBuf::from(".")),
        env: vec![(
            std::ffi::OsString::from("STEAM_COMPAT_DATA_PATH"),
            std::ffi::OsString::from("/compatdata/220"),
        )],
    };
    assert_eq!(cmd.program, std::path::PathBuf::from("studiomdl.exe"));
    assert_eq!(cmd.args.len(), 2);
    assert_eq!(cmd.env.len(), 1);
}

#[test]
fn tool_error_variants_display() {
    let not_found = ToolError::NotFound(std::path::PathBuf::from("missing.exe"));
    assert!(format!("{:?}", not_found).contains("NotFound"));

    let failed = ToolError::Failed(1);
    assert_eq!(format!("{:?}", failed), "Failed(1)");

    let reported = ToolError::Reported("ERROR: bad model".to_string());
    assert!(format!("{:?}", reported).contains("ERROR: bad model"));

    assert_eq!(format!("{:?}", ToolError::Cancelled), "Cancelled");

    let io_err = ToolError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "x"));
    assert!(format!("{:?}", io_err).contains("Io"));
}

#[test]
fn settings_default_theme() {
    let settings = Settings {
        games: Vec::new(),
        theme: ThemeChoice::System,
    };
    assert_eq!(settings.theme, ThemeChoice::System);
    assert_eq!(settings.games.len(), 0);
}

#[test]
fn settings_roundtrip_theme() {
    let settings = Settings {
        games: Vec::new(),
        theme: ThemeChoice::Dark,
    };
    assert_eq!(settings.theme, ThemeChoice::Dark);
}

#[test]
fn tool_runner_trait_is_object_safe() {
    fn _assert_object_safe(_: &dyn ToolRunner) {}
    let _ = _assert_object_safe as fn(&dyn ToolRunner);
}
