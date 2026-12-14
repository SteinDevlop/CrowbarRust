use cr_game::search::{Library, search_file};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

/// Crea una biblioteca simulada con un juego y sus archivos.
/// Estructura: <root>/library/steamapps/common/<game>/{bin/studiomdl.exe, gameinfo.txt, <files>}
fn setup_library(
    root: &Path,
    library_name: &str,
    game_name: &str,
    files: &[(&str, &[u8])],
) -> PathBuf {
    let lib_path = root.join(library_name);
    let common = lib_path.join("steamapps").join("common");
    let game_dir = common.join(game_name);

    fs::create_dir_all(game_dir.join("bin")).unwrap();
    fs::write(game_dir.join("bin").join("studiomdl.exe"), b"fake").unwrap();
    fs::write(game_dir.join("gameinfo.txt"), b"fake").unwrap();

    for (rel_path, contents) in files {
        let full = game_dir.join(rel_path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, contents).unwrap();
    }

    lib_path
}

#[test]
fn search_file_finds_all_copies_in_order() {
    let root = temp_root("cr_game_search_order");
    let lib1 = setup_library(
        &root,
        "library1",
        "game1",
        &[("models/player.mdl", b"copy1")],
    );
    let lib2 = setup_library(
        &root,
        "library2",
        "game1",
        &[("models/player.mdl", b"copy2")],
    );

    let games1 = cr_game::setup::detect(&lib1.join("steamapps").join("common")).unwrap();
    let games2 = cr_game::setup::detect(&lib2.join("steamapps").join("common")).unwrap();

    let libraries = vec![
        Library {
            path: lib1.clone(),
            games: games1,
        },
        Library {
            path: lib2.clone(),
            games: games2,
        },
    ];

    let results = search_file(&libraries, "models/player.mdl").unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].game_name, "game1");
    assert_eq!(results[0].library_path, lib1);
    assert_eq!(results[1].game_name, "game1");
    assert_eq!(results[1].library_path, lib2);
}

#[test]
fn search_file_returns_empty_when_not_found() {
    let root = temp_root("cr_game_search_empty");
    let lib1 = setup_library(&root, "library1", "game1", &[]);

    let games1 = cr_game::setup::detect(&lib1.join("steamapps").join("common")).unwrap();
    let libraries = vec![Library {
        path: lib1,
        games: games1,
    }];

    let results = search_file(&libraries, "nonexistent.mdl").unwrap();
    assert!(results.is_empty());
}

#[test]
fn search_file_only_finds_files_inside_game_dirs() {
    let root = temp_root("cr_game_search_game_dirs");
    let lib1 = setup_library(&root, "library1", "game1", &[]);

    // Archivo fuera de cualquier juego (directamente en la biblioteca)
    let outside = lib1.join("outside.mdl");
    fs::write(&outside, b"outside").unwrap();

    let games1 = cr_game::setup::detect(&lib1.join("steamapps").join("common")).unwrap();
    let libraries = vec![Library {
        path: lib1,
        games: games1,
    }];

    let results = search_file(&libraries, "outside.mdl").unwrap();
    assert!(results.is_empty());
}

#[test]
fn search_file_skips_libraries_with_no_games() {
    let root = temp_root("cr_game_search_no_games");
    let lib1 = root.join("library1");
    fs::create_dir_all(&lib1).unwrap();

    let libraries = vec![Library {
        path: lib1,
        games: vec![],
    }];

    let results = search_file(&libraries, "any.mdl").unwrap();
    assert!(results.is_empty());
}
