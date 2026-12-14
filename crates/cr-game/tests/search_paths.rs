use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use cr_app::game_files::GameFiles;
use cr_app::package::{PackageEntry, PackageError, PackageOpener, PackageReader};
use cr_app::ports::RelPath;
use cr_domain::ids::Checksum;
use cr_game::search_paths::SearchPaths;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cr-game-sp-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

struct FakePackage {
    files: Vec<(String, Vec<u8>)>,
}

impl PackageReader for FakePackage {
    fn entries(&self) -> Result<Vec<PackageEntry>, PackageError> {
        Ok(self
            .files
            .iter()
            .map(|(path, contents)| PackageEntry {
                path: RelPath::new(path).unwrap(),
                size: contents.len() as u64,
                crc32: Checksum(0),
            })
            .collect())
    }

    fn read(&self, path: &RelPath) -> Result<Vec<u8>, PackageError> {
        self.files
            .iter()
            .find(|(p, _)| p.eq_ignore_ascii_case(path.as_str()))
            .map(|(_, contents)| contents.clone())
            .ok_or_else(|| PackageError::NotFound(path.as_str().to_string()))
    }
}

/// Abre cualquier `.vpk` usando el contenido registrado por nombre de archivo.
#[derive(Default)]
struct FakeOpener {
    packages: HashMap<String, Vec<(String, Vec<u8>)>>,
}

impl PackageOpener for FakeOpener {
    fn open(&self, path: &Path) -> Result<Box<dyn PackageReader>, PackageError> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let files = self
            .packages
            .get(&name)
            .ok_or_else(|| PackageError::NotFound(name.clone()))?;
        Ok(Box::new(FakePackage {
            files: files.clone(),
        }))
    }
}

fn write_gameinfo(dir: &Path, search_paths: &[&str]) {
    let entries: String = search_paths
        .iter()
        .map(|path| format!("\t\t\t\"game\"\t\t\"{path}\"\n"))
        .collect();
    let text = format!(
        "\"GameInfo\"\n{{\n\t\"game\"\t\t\"Test\"\n\t\"FileSystem\"\n\t{{\n\t\t\"SearchPaths\"\n\t\t{{\n{entries}\t\t}}\n\t}}\n}}\n"
    );
    fs::write(dir.join("gameinfo.txt"), text).unwrap();
}

#[test]
fn resolves_gameinfo_path_and_skips_missing() {
    let dir = temp_dir("gameinfo_path");
    fs::create_dir_all(dir.join("models")).unwrap();
    fs::write(dir.join("models/wood.mdl"), b"mdl").unwrap();
    write_gameinfo(&dir, &["|gameinfo_path|", "|gameinfo_path|/does_not_exist"]);

    let paths = SearchPaths::from_gameinfo(&dir, &FakeOpener::default()).unwrap();
    let found = paths
        .find_all(&RelPath::new("models/wood.mdl").unwrap())
        .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].search_path, dir);
    assert_eq!(found[0].in_package, None);
    assert_eq!(
        paths
            .read(&found[0], &RelPath::new("models/wood.mdl").unwrap())
            .unwrap(),
        b"mdl".to_vec()
    );
}

#[test]
fn missing_gameinfo_uses_game_dir() {
    let dir = temp_dir("no_gameinfo");
    fs::write(dir.join("a.txt"), b"a").unwrap();

    let paths = SearchPaths::from_gameinfo(&dir, &FakeOpener::default()).unwrap();
    let found = paths.find_all(&RelPath::new("a.txt").unwrap()).unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].priority, 0);
}

#[test]
fn expands_all_source_engine_paths() {
    let base = temp_dir("engine");
    let game = base.join("mygame");
    fs::create_dir_all(game.join("models")).unwrap();
    fs::create_dir_all(base.join("shared/models")).unwrap();
    fs::write(base.join("shared/models/platform.mdl"), b"shared").unwrap();
    write_gameinfo(
        &game,
        &["|gameinfo_path|", "|all_source_engine_paths|/shared"],
    );

    let paths = SearchPaths::from_gameinfo(&game, &FakeOpener::default()).unwrap();
    let found = paths
        .find_all(&RelPath::new("models/platform.mdl").unwrap())
        .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].search_path, base.join("shared"));
    assert_eq!(found[0].priority, 1);
}

#[test]
fn expands_wildcards_in_order() {
    let dir = temp_dir("wildcard");
    for custom in ["custom/a", "custom/b"] {
        fs::create_dir_all(dir.join(custom)).unwrap();
        fs::write(dir.join(custom).join("same.vtf"), b"x").unwrap();
    }
    write_gameinfo(&dir, &["|gameinfo_path|/custom/*"]);

    let paths = SearchPaths::from_gameinfo(&dir, &FakeOpener::default()).unwrap();
    let found = paths.find_all(&RelPath::new("same.vtf").unwrap()).unwrap();

    assert_eq!(found.len(), 2);
    assert_eq!(found[0].search_path, dir.join("custom/a"));
    assert_eq!(found[0].priority, 0);
    assert_eq!(found[1].search_path, dir.join("custom/b"));
    assert_eq!(found[1].priority, 1);
}

#[test]
fn lookup_ignores_case() {
    let dir = temp_dir("case");
    fs::create_dir_all(dir.join("Materials")).unwrap();
    fs::write(dir.join("Materials/Wood.VTF"), b"vtf").unwrap();
    write_gameinfo(&dir, &["|gameinfo_path|"]);

    let paths = SearchPaths::from_gameinfo(&dir, &FakeOpener::default()).unwrap();
    let rel = RelPath::new("materials/wood.vtf").unwrap();
    let found = paths.find_all(&rel).unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(paths.read(&found[0], &rel).unwrap(), b"vtf".to_vec());
}

#[test]
fn finds_and_reads_inside_packages() {
    let dir = temp_dir("package");
    write_gameinfo(&dir, &["|gameinfo_path|"]);
    fs::write(dir.join("pak01.vpk"), b"placeholder").unwrap();

    let mut opener = FakeOpener::default();
    opener.packages.insert(
        "pak01.vpk".to_string(),
        vec![("materials/wood.vtf".to_string(), b"from-package".to_vec())],
    );

    let paths = SearchPaths::from_gameinfo(&dir, &opener).unwrap();
    let rel = RelPath::new("materials/wood.vtf").unwrap();
    let found = paths.find_all(&rel).unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].in_package, Some(dir.join("pak01.vpk")));
    assert_eq!(
        paths.read(&found[0], &rel).unwrap(),
        b"from-package".to_vec()
    );
}
