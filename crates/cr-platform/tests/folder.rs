use cr_app::ports::{FileStore, ModelSource, RelPath};
use cr_platform::folder::FolderSource;
use std::fs;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("cr-platform-test-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn read_existing_file_returns_bytes() {
    let dir = temp_dir("read_existing");
    fs::write(dir.join("model.mdl"), b"IDST\x01\x00\x00\x00").unwrap();

    let source = FolderSource::new(&dir);
    let path = RelPath::new("model.mdl").unwrap();

    let result = source.read(&path).unwrap();
    assert_eq!(result, Some(b"IDST\x01\x00\x00\x00".to_vec()));
}

#[test]
fn read_missing_file_returns_none() {
    let dir = temp_dir("read_missing");
    let source = FolderSource::new(&dir);
    let path = RelPath::new("missing.mdl").unwrap();

    let result = source.read(&path).unwrap();
    assert_eq!(result, None);
}

#[test]
fn read_nested_file_returns_bytes() {
    let dir = temp_dir("read_nested");
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("sub").join("model.mdl"), b"IDST\x02\x00\x00\x00").unwrap();

    let source = FolderSource::new(&dir);
    let path = RelPath::new("sub/model.mdl").unwrap();

    let result = source.read(&path).unwrap();
    assert_eq!(result, Some(b"IDST\x02\x00\x00\x00".to_vec()));
}

#[test]
fn list_models_returns_only_mdl_files() {
    let dir = temp_dir("list_models");
    fs::write(dir.join("a.mdl"), b"a").unwrap();
    fs::write(dir.join("b.mdl"), b"b").unwrap();
    fs::write(dir.join("c.vvd"), b"c").unwrap();
    fs::write(dir.join("d.txt"), b"d").unwrap();

    let source = FolderSource::new(&dir);
    let result = source.list_models(false).unwrap();

    let mut paths: Vec<&str> = result.iter().map(|p| p.as_str()).collect();
    paths.sort();
    assert_eq!(paths, vec!["a.mdl", "b.mdl"]);
}

#[test]
fn list_models_recursive_includes_subdirectories() {
    let dir = temp_dir("list_recursive");
    fs::write(dir.join("root.mdl"), b"root").unwrap();
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("sub").join("nested.mdl"), b"nested").unwrap();

    let source = FolderSource::new(&dir);
    let result = source.list_models(true).unwrap();

    let mut paths: Vec<&str> = result.iter().map(|p| p.as_str()).collect();
    paths.sort();
    assert_eq!(paths, vec!["root.mdl", "sub/nested.mdl"]);
}

#[test]
fn list_models_non_recursive_excludes_subdirectories() {
    let dir = temp_dir("list_nonrecursive");
    fs::write(dir.join("root.mdl"), b"root").unwrap();
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("sub").join("nested.mdl"), b"nested").unwrap();

    let source = FolderSource::new(&dir);
    let result = source.list_models(false).unwrap();

    let paths: Vec<&str> = result.iter().map(|p| p.as_str()).collect();
    assert_eq!(paths, vec!["root.mdl"]);
}

#[test]
fn write_creates_file_and_can_read_back() {
    let dir = temp_dir("write");
    let source = FolderSource::new(&dir);
    let path = RelPath::new("model.mdl").unwrap();

    source.write(&path, b"IDST\x03\x00\x00\x00").unwrap();

    let result = source.read(&path).unwrap();
    assert_eq!(result, Some(b"IDST\x03\x00\x00\x00".to_vec()));
}

#[test]
fn write_creates_parent_directories() {
    let dir = temp_dir("write_parents");
    let source = FolderSource::new(&dir);
    let path = RelPath::new("sub/deep/model.mdl").unwrap();

    source.write(&path, b"data").unwrap();

    let result = source.read(&path).unwrap();
    assert_eq!(result, Some(b"data".to_vec()));
}
