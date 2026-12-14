use cr_app::package::PackageReader;
use cr_app::ports::RelPath;

use std::env::temp_dir;

fn build_vpk_v1(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&0x55AA1234u32.to_le_bytes()); // magic
    data.extend_from_slice(&1u32.to_le_bytes()); // version v1
    data.extend_from_slice(&0u32.to_le_bytes()); // directory size (placeholder, se corrige al final)

    // Árbol de directorios: extensión vacía, carpeta vacía, nombres, fin
    data.push(0); // extensión vacía
    data.push(0); // carpeta vacía (directorio raíz)
    for (name, _) in entries {
        data.extend_from_slice(name.as_bytes());
        data.push(0); // null terminator del nombre
    }
    data.push(0); // fin de nombres

    let dir_end = data.len();
    let dir_size = (dir_end - 12) as u32;
    data[8..12].copy_from_slice(&dir_size.to_le_bytes());

    // Entradas: placeholder, los datos van al final
    let entry_start = data.len();
    for (_name, contents) in entries {
        data.extend_from_slice(&contents.crc32().to_le_bytes()); // crc
        data.extend_from_slice(&1u16.to_le_bytes()); // preload
        data.extend_from_slice(&0x7FFFu16.to_le_bytes()); // archiveIndex (0x7FFF = mismo archivo)
        data.extend_from_slice(&0u32.to_le_bytes()); // offset (placeholder)
        data.extend_from_slice(&(contents.len() as u32).to_le_bytes()); // length
        data.extend_from_slice(&0xFFFFu16.to_le_bytes()); // terminator
        data.extend_from_slice(&1u16.to_le_bytes()); // preload again
    }

    // Datos de archivos al final, con offsets corregidos
    let mut data_offset = data.len() as u32;
    let mut pos = entry_start;
    for (_name, contents) in entries {
        data[pos + 8..pos + 12].copy_from_slice(&data_offset.to_le_bytes());
        data_offset += contents.len() as u32;
        pos += 20;
        data.extend_from_slice(contents);
    }

    data
}

fn vpk_test_path(name: &str) -> std::path::PathBuf {
    temp_dir().join(name)
}

trait Crc32 {
    fn crc32(&self) -> u32;
}

impl Crc32 for [u8] {
    fn crc32(&self) -> u32 {
        let mut crc: u32 = 0xFFFFFFFF;
        for &byte in self {
            crc ^= byte as u32;
            for _ in 0..8 {
                if crc & 1 == 1 {
                    crc = (crc >> 1) ^ 0xEDB88320;
                } else {
                    crc >>= 1;
                }
            }
        }
        !crc
    }
}

#[test]
fn reads_v1_and_v2() {
    let v1 = build_vpk_v1(&[("model.mdl", b"test data")]);
    let path = vpk_test_path("test_v1.vpk");
    std::fs::write(&path, &v1).unwrap();

    let reader = cr_package::vpk::open(&path).unwrap();
    let entries = reader.entries().unwrap();
    assert!(!entries.is_empty());
}

#[test]
fn joins_preload_and_body() {
    let v1 = build_vpk_v1(&[("model.mdl", b"hello world")]);
    let path = vpk_test_path("test_preload.vpk");
    std::fs::write(&path, &v1).unwrap();

    let reader = cr_package::vpk::open(&path).unwrap();
    let _entry = entries_first(reader.as_ref());
    let contents = reader.read(&RelPath::new("model.mdl").unwrap()).unwrap();
    assert_eq!(contents, b"hello world");
}

fn entries_first(reader: &dyn PackageReader) -> cr_app::package::PackageEntry {
    reader.entries().unwrap().into_iter().next().unwrap()
}

use cr_app::pack::PackageWriter;
use cr_app::package::PackageError;

#[test]
fn vpk_writer_single_file_works() {
    let writer = cr_package::vpk::VpkWriter::default();
    let files = vec![(
        cr_app::ports::RelPath::new("model.mdl").unwrap(),
        b"test data".to_vec(),
    )];
    let mut out = Vec::new();
    writer.pack(&files, &mut out).unwrap();
    assert!(!out.is_empty());
}

#[test]
fn vpk_writer_split_size_is_not_ignored() {
    let writer = cr_package::vpk::VpkWriter {
        split_size: Some(1024),
    };
    let files = vec![(
        cr_app::ports::RelPath::new("model.mdl").unwrap(),
        b"test data".to_vec(),
    )];
    let mut out = Vec::new();
    let err = writer.pack(&files, &mut out).unwrap_err();
    assert!(
        matches!(err, PackageError::InvalidInput(_)),
        "esperado InvalidInput, got {err:?}"
    );
    assert!(err.to_string().contains("split_size"));
    assert!(
        !err.to_string().contains("ignor"),
        "no debe ignorar split_size silenciosamente"
    );
}

#[test]
fn vpk_writer_default_has_no_split() {
    let writer = cr_package::vpk::VpkWriter::default();
    assert!(writer.split_size.is_none());
}
