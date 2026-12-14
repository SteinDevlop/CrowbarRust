use std::io::Write;
use std::path::{Path, PathBuf};

use cr_app::pack::{AtomicOutput, PackFolder, PackageWriter};
use cr_app::package::{FolderFiles, PackageError};
use cr_app::ports::RelPath;

struct FakeFolder {
    root: PathBuf,
    files: Vec<(RelPath, Vec<u8>)>,
}

impl FolderFiles for FakeFolder {
    fn files(&self) -> Result<Vec<(RelPath, Vec<u8>)>, cr_app::ports::StoreError> {
        Ok(self.files.clone())
    }

    fn root(&self) -> Option<&Path> {
        Some(&self.root)
    }
}

struct FakeWriter;

impl PackageWriter for FakeWriter {
    fn pack(&self, files: &[(RelPath, Vec<u8>)], out: &mut dyn Write) -> Result<(), PackageError> {
        for (path, contents) in files {
            out.write_all(path.as_str().as_bytes())
                .map_err(PackageError::Io)?;
            out.write_all(contents).map_err(PackageError::Io)?;
        }
        Ok(())
    }
}

struct FailingWriter;

impl PackageWriter for FailingWriter {
    fn pack(
        &self,
        _files: &[(RelPath, Vec<u8>)],
        _out: &mut dyn Write,
    ) -> Result<(), PackageError> {
        Err(PackageError::InvalidInput("boom".to_string()))
    }
}

/// Salida atómica simulada: solo publica el contenido si el cierre no falla.
#[derive(Default)]
struct FakeOutput {
    written: std::cell::RefCell<Option<(PathBuf, Vec<u8>)>>,
}

impl AtomicOutput for FakeOutput {
    fn write_with(
        &self,
        path: &Path,
        write: &mut dyn FnMut(&mut dyn Write) -> Result<(), PackageError>,
    ) -> Result<(), PackageError> {
        let mut buffer = Vec::new();
        write(&mut buffer)?;
        *self.written.borrow_mut() = Some((path.to_path_buf(), buffer));
        Ok(())
    }
}

fn rel(path: &str) -> RelPath {
    RelPath::new(path).unwrap()
}

#[test]
fn packs_all_files() {
    let folder = FakeFolder {
        root: PathBuf::from("in"),
        files: vec![
            (rel("a.txt"), b"a".to_vec()),
            (rel("sub/b.txt"), b"b".to_vec()),
        ],
    };
    let output = FakeOutput::default();
    let pack = PackFolder {
        writer: &FakeWriter,
        output: &output,
    };

    pack.execute(&folder, Path::new("out.pak")).unwrap();

    let written = output.written.borrow();
    let (path, bytes) = written.as_ref().unwrap();
    assert_eq!(path, Path::new("out.pak"));
    assert_eq!(bytes, b"a.txtasub/b.txtb");
}

#[test]
fn rejects_empty_input() {
    let folder = FakeFolder {
        root: PathBuf::from("in"),
        files: vec![],
    };
    let output = FakeOutput::default();
    let pack = PackFolder {
        writer: &FakeWriter,
        output: &output,
    };

    let err = pack.execute(&folder, Path::new("out.pak")).unwrap_err();
    assert!(matches!(err, PackageError::InvalidInput(message) if message.contains("no files")));
    assert!(output.written.borrow().is_none());
}

#[test]
fn rejects_output_inside_input() {
    let folder = FakeFolder {
        root: PathBuf::from("game/content"),
        files: vec![(rel("a.txt"), b"a".to_vec())],
    };
    let output = FakeOutput::default();
    let pack = PackFolder {
        writer: &FakeWriter,
        output: &output,
    };

    let err = pack
        .execute(&folder, Path::new("game/content/out.pak"))
        .unwrap_err();
    assert!(matches!(err, PackageError::InvalidInput(message) if message.contains("inside")));
    assert!(output.written.borrow().is_none());
}

#[test]
fn failed_pack_leaves_no_output() {
    let folder = FakeFolder {
        root: PathBuf::from("in"),
        files: vec![(rel("a.txt"), b"a".to_vec())],
    };
    let output = FakeOutput::default();
    let pack = PackFolder {
        writer: &FailingWriter,
        output: &output,
    };

    let err = pack.execute(&folder, Path::new("out.pak")).unwrap_err();
    assert!(matches!(err, PackageError::InvalidInput(_)));
    assert!(output.written.borrow().is_none());
}
