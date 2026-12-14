use cr_game::steam::libraries;

#[test]
fn reads_multiple_libraries_skipping_missing() {
    let temp_dir = std::env::temp_dir().join("cr_game_test_steam");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    let steamapps = temp_dir.join("steamapps");
    std::fs::create_dir_all(&steamapps).unwrap();

    let vdf_content = r#""libraryfolders"
    {
        "0"
        {
            "path" "/steam/library1"
            "time" "1234567890"
        }
        "1"
        {
            "path" "/steam/library2"
            "time" "1234567891"
        }
    }"#;

    std::fs::write(steamapps.join("libraryfolders.vdf"), vdf_content).unwrap();

    std::fs::create_dir_all(temp_dir.join("library1")).unwrap();

    let result = libraries(&temp_dir);
    if let Err(ref e) = result {
        eprintln!("libraries error: {e:?}");
    }
    assert!(result.is_ok());

    let libs = result.unwrap();
    assert!(!libs.is_empty());
    assert!(libs.iter().any(|l| l.ends_with("library1")));
}
