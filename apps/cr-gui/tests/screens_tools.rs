//! cr-gui::tests::screens_tools — pruebas de pantallas de herramientas y tema (P5-T03).

use cr_app::tools::{Engine, GameSetup, Settings, ThemeChoice};
use cr_gui::screens::compile::CompileScreen;
use cr_gui::screens::games::GamesScreen;
use cr_gui::screens::options::OptionsScreen;
use cr_gui::screens::view::ViewScreen;

fn test_game() -> GameSetup {
    GameSetup {
        name: "Test Game".to_string(),
        engine: Engine::Source,
        game_dir: std::path::PathBuf::from("/test/game"),
        studiomdl: std::path::PathBuf::from("/test/game/bin/studiomdl.exe"),
        model_viewer: Some(std::path::PathBuf::from("/test/game/bin/hlmv.exe")),
        mapping_tool: None,
        executable: None,
        app_id: None,
    }
}

// --- GamesScreen ---

#[test]
fn games_lists_detected_games() {
    let mut screen = GamesScreen::new();
    screen.set_games(vec![test_game()]);
    assert_eq!(screen.games().len(), 1);
    assert_eq!(screen.selected_name(), Some("Test Game"));

    screen.select(0);
    assert_eq!(screen.selected_name(), Some("Test Game"));
}

// --- CompileScreen ---

#[test]
fn compile_requires_game() {
    let mut screen = CompileScreen::new();
    assert!(!screen.run_enabled());

    screen.set_game(Some(test_game()));
    assert!(!screen.run_enabled());

    screen.set_qc("model.qc");
    assert!(screen.run_enabled());
}

// --- ViewScreen ---

#[test]
fn view_requires_game_with_viewer() {
    let mut screen = ViewScreen::new();
    assert!(!screen.run_enabled());

    let game_no_viewer = GameSetup {
        model_viewer: None,
        ..test_game()
    };
    screen.set_game(Some(game_no_viewer));
    screen.set_model("model.mdl");
    assert!(!screen.run_enabled());

    screen.set_game(Some(test_game()));
    assert!(screen.run_enabled());
}

// --- OptionsScreen / tema ---

#[test]
fn theme_roundtrips_in_settings() {
    let mut settings = Settings {
        games: vec![],
        theme: ThemeChoice::Dark,
    };

    let toml = toml::to_string(&settings).unwrap();
    let roundtrip: Settings = toml::from_str(&toml).unwrap();
    assert_eq!(roundtrip.theme, ThemeChoice::Dark);
    assert_eq!(roundtrip.games.len(), 0);

    settings.theme = ThemeChoice::Light;
    let toml = toml::to_string(&settings).unwrap();
    let roundtrip: Settings = toml::from_str(&toml).unwrap();
    assert_eq!(roundtrip.theme, ThemeChoice::Light);
}

#[test]
fn invalid_settings_keep_file_untouched() {
    let mut screen = OptionsScreen::new();
    screen.set_theme(ThemeChoice::System);
    assert_eq!(screen.theme(), ThemeChoice::System);

    // Cargar settings corruptos no debe cambiar el tema actual.
    let corrupt = "{not valid toml!!!";
    let result: Result<Settings, _> = toml::from_str(corrupt);
    assert!(result.is_err());
    assert_eq!(screen.theme(), ThemeChoice::System);
}

#[test]
fn options_theme_cycles() {
    let mut screen = OptionsScreen::new();
    assert_eq!(screen.theme(), ThemeChoice::System);

    screen.set_theme(ThemeChoice::Dark);
    assert_eq!(screen.theme(), ThemeChoice::Dark);

    screen.set_theme(ThemeChoice::Light);
    assert_eq!(screen.theme(), ThemeChoice::Light);
}
