use cr_app::package::FolderFiles;
use cr_platform::folder::DiskFolder;
use std::fs;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("cr-platform-files-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn lists_all_files_recursively_with_forward_slashes() {
    let dir = temp_dir("all");
    fs::write(dir.join("a.txt"), b"a").unwrap();
    fs::create_dir_all(dir.join("sub").join("deep")).unwrap();
    fs::write(dir.join("sub").join("b.txt"), b"b").unwrap();
    fs::write(dir.join("sub").join("deep").join("c.txt"), b"c").unwrap();

    let folder = DiskFolder::new(&dir);
    let files = folder.files().unwrap();

    let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(paths, vec!["a.txt", "sub/b.txt", "sub/deep/c.txt"]);

    let contents: Vec<&[u8]> = files.iter().map(|(_, c)| c.as_slice()).collect();
    assert_eq!(contents, vec![b"a".as_slice(), b"b", b"c"]);
}

#[test]
fn empty_folder_lists_no_files() {
    let dir = temp_dir("empty");
    let folder = DiskFolder::new(&dir);
    assert!(folder.files().unwrap().is_empty());
}
