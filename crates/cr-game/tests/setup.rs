use cr_app::tools::Engine;
use cr_game::setup::detect;

#[test]
fn detects_game_with_bin_studiomdl() {
    let temp_dir = std::env::temp_dir().join("cr_game_test_setup");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    let game_dir = temp_dir.join("Half-Life 2");
    std::fs::create_dir_all(game_dir.join("bin")).unwrap();
    std::fs::write(game_dir.join("bin/studiomdl.exe"), b"fake studiomdl").unwrap();
    std::fs::write(
        game_dir.join("gameinfo.txt"),
        r#""GameInfo" { "game" "Half-Life 2" }"#,
    )
    .unwrap();

    let result = detect(&temp_dir);
    assert!(result.is_ok());

    let games = result.unwrap();
    assert!(games.iter().any(|g| g.name == "Half-Life 2"));
    assert!(games.iter().any(|g| g.engine == Engine::Source));
    assert!(
        games
            .iter()
            .any(|g| g.studiomdl.ends_with("bin/studiomdl.exe"))
    );
}
