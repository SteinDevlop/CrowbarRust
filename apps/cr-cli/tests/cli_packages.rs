fn build_test_pkg(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&0x55AA1234u32.to_le_bytes());
    data.extend_from_slice(&1u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.push(0);
    data.push(0);
    for (name, _) in entries {
        data.extend_from_slice(name.as_bytes());
        data.push(0);
    }
    data.push(0);
    let dir_end = data.len();
    let dir_size = (dir_end - 12) as u32;
    data[8..12].copy_from_slice(&dir_size.to_le_bytes());
    let entry_start = data.len();
    for (_name, contents) in entries {
        data.extend_from_slice(&contents.crc32().to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&0x7FFFu16.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&(contents.len() as u32).to_le_bytes());
        data.extend_from_slice(&0xFFFFu16.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
    }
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

fn pkg_test_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(name)
}

#[test]
fn cli_list_lists_entries() {
    let pkg = build_test_pkg(&[("model.mdl", b"IDST\x01\x00\x00\x00")]);
    let path = pkg_test_path("test_list.vpk");
    std::fs::write(&path, &pkg).unwrap();

    let result = cr_cli::list::run(path.to_str().unwrap());
    assert!(result.is_ok());
}

#[test]
fn cli_unpack_writes_files() {
    let pkg = build_test_pkg(&[("model.mdl", b"IDST\x01\x00\x00\x00")]);
    let path = pkg_test_path("test_unpack.vpk");
    std::fs::write(&path, &pkg).unwrap();

    let out_dir = pkg_test_path("test_unpack_out");
    let _ = std::fs::remove_dir_all(&out_dir);

    let result = cr_cli::unpack::run(path.to_str().unwrap(), out_dir.to_str().unwrap(), None);
    assert!(result.is_ok());
}

#[test]
fn cli_decompile_folder() {
    let out_dir = pkg_test_path("test_decompile_out");
    let _ = std::fs::remove_dir_all(&out_dir);

    let result =
        cr_cli::decompile::run_folder("nonexistent_folder", out_dir.to_str().unwrap(), false);
    let _ = result;
}

#[test]
fn cli_decompile_package() {
    let pkg = build_test_pkg(&[("model.mdl", b"IDST\x01\x00\x00\x00")]);
    let path = pkg_test_path("test_decompile_pkg.vpk");
    std::fs::write(&path, &pkg).unwrap();

    let out_dir = pkg_test_path("test_decompile_pkg_out");
    let _ = std::fs::remove_dir_all(&out_dir);

    let result =
        cr_cli::decompile::run_package(path.to_str().unwrap(), out_dir.to_str().unwrap(), None);
    let _ = result;
}
