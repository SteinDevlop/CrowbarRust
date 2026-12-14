use cr_app::ports::RelPath;

use std::env::temp_dir;
use std::fs;
use std::path::PathBuf;

fn vpk_test_path(name: &str) -> PathBuf {
    temp_dir().join(name)
}

fn gma_test_path(name: &str) -> PathBuf {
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

fn slice(bytes: &'static [u8]) -> &'static [u8] {
    bytes
}

#[test]
fn write_vpk_roundtrip_reads_back_all_entries() {
    let entries: &[(&str, &[u8])] = &[
        ("model.mdl", slice(b"IDST\x01\x00\x00\x00")),
        ("model.vvd", slice(b"IDSV\x01\x00\x00\x00")),
        ("readme.txt", slice(b"hello world")),
    ];
    let path = vpk_test_path("write_roundtrip.vpk");
    let _ = fs::remove_file(&path);

    cr_package::vpk::write_vpk(&path, entries).unwrap();

    let reader = cr_package::vpk::open(&path).unwrap();
    let read_entries = reader.entries().unwrap();
    assert_eq!(read_entries.len(), entries.len());

    for (name, contents) in entries {
        let rel = RelPath::new(name).unwrap();
        let read_contents = reader.read(&rel).unwrap();
        assert_eq!(read_contents, *contents);
        let entry = read_entries
            .iter()
            .find(|e| e.path.as_str() == *name)
            .expect("entry should exist");
        assert_eq!(entry.size, contents.len() as u64);
        assert_eq!(entry.crc32.0 as u32, contents.crc32());
    }
}

#[test]
fn write_vpk_empty_entries_produces_valid_file() {
    let entries: &[(&str, &[u8])] = &[];
    let path = vpk_test_path("write_empty.vpk");
    let _ = fs::remove_file(&path);

    cr_package::vpk::write_vpk(&path, entries).unwrap();

    let reader = cr_package::vpk::open(&path).unwrap();
    let read_entries = reader.entries().unwrap();
    assert!(read_entries.is_empty());
}

#[test]
fn write_gma_roundtrip_reads_back_all_entries() {
    let entries: &[(&str, &[u8])] = &[
        ("model.mdl", slice(b"IDST\x01\x00\x00\x00")),
        ("material.vmt", slice(b"VertexLitGeneric")),
    ];
    let path = gma_test_path("write_roundtrip.gma");
    let _ = fs::remove_file(&path);

    cr_package::gma::write_gma(&path, entries, "test_addon", "Test Addon", "tester").unwrap();

    let reader = cr_package::gma::open(&path).unwrap();
    let read_entries = reader.entries().unwrap();
    assert_eq!(read_entries.len(), entries.len());

    for (name, contents) in entries {
        let rel = RelPath::new(name).unwrap();
        let read_contents = reader.read(&rel).unwrap();
        assert_eq!(read_contents, *contents);
        let entry = read_entries
            .iter()
            .find(|e| e.path.as_str() == *name)
            .expect("entry should exist");
        assert_eq!(entry.size, contents.len() as u64);
        assert_eq!(entry.crc32.0 as u32, contents.crc32());
    }
}

#[test]
fn gma_has_trailing_crc() {
    let files = vec![(RelPath::new("a.txt").unwrap(), b"a".to_vec())];
    let bytes = cr_package::gma::build_gma(&files, "name", "description", "author").unwrap();
    assert!(bytes.len() > 4);

    let (body, trailer) = bytes.split_at(bytes.len() - 4);
    let expected = u32::from_le_bytes([trailer[0], trailer[1], trailer[2], trailer[3]]);
    assert_eq!(expected, body.crc32());
}

#[test]
fn write_gma_empty_entries_produces_valid_file() {
    let entries: &[(&str, &[u8])] = &[];
    let path = gma_test_path("write_empty.gma");
    let _ = fs::remove_file(&path);

    cr_package::gma::write_gma(&path, entries, "empty_addon", "Empty Addon", "tester").unwrap();

    let reader = cr_package::gma::open(&path).unwrap();
    let read_entries = reader.entries().unwrap();
    assert!(read_entries.is_empty());
}
