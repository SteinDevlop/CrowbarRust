use std::fs;
use std::path::PathBuf;

use cr_app::pack::AtomicOutput;
use cr_app::package::PackageError;
use cr_platform::atomic::DiskAtomicOutput;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cr-platform-atomic-{}-{}",
        std::process::id(),
        name
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn writes_destination_on_success() {
    let dir = temp_dir("ok");
    let dest = dir.join("out.bin");

    DiskAtomicOutput
        .write_with(&dest, &mut |out| {
            out.write_all(b"hello").map_err(PackageError::Io)
        })
        .unwrap();

    assert_eq!(fs::read(&dest).unwrap(), b"hello");
    let leftovers: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p != &dest)
        .collect();
    assert!(leftovers.is_empty(), "temporales sobrantes: {leftovers:?}");
}

#[test]
fn failed_write_leaves_no_file() {
    let dir = temp_dir("fail");
    let dest = dir.join("out.bin");

    let result = DiskAtomicOutput.write_with(&dest, &mut |out| {
        out.write_all(b"partial").map_err(PackageError::Io)?;
        Err(PackageError::InvalidInput("boom".to_string()))
    });

    assert!(result.is_err());
    assert!(!dest.exists());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
}

#[test]
fn overwrites_existing_destination() {
    let dir = temp_dir("overwrite");
    let dest = dir.join("out.bin");
    fs::write(&dest, b"old").unwrap();

    DiskAtomicOutput
        .write_with(&dest, &mut |out| {
            out.write_all(b"new").map_err(PackageError::Io)
        })
        .unwrap();

    assert_eq!(fs::read(&dest).unwrap(), b"new");
}
