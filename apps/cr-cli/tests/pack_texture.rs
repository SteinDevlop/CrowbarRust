use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cr-cli-cmd-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Carpeta de entrada separada del destino (el destino no puede caer dentro).
fn input_dir(root: &std::path::Path, name: &str) -> PathBuf {
    let input = root.join(name);
    fs::create_dir_all(&input).unwrap();
    input
}

#[test]
fn packs_folder_into_vpk() {
    let root = temp_dir("pack_vpk");
    let input = input_dir(&root, "input");
    fs::write(input.join("a.txt"), b"a").unwrap();
    fs::create_dir_all(input.join("sub")).unwrap();
    fs::write(input.join("sub").join("b.txt"), b"b").unwrap();
    let out = root.join("out.vpk");

    cr_cli::pack::run(input.to_str().unwrap(), "vpk", out.to_str().unwrap()).unwrap();

    let reader = cr_package::vpk::open(&out).unwrap();
    let mut paths: Vec<String> = reader
        .entries()
        .unwrap()
        .iter()
        .map(|e| e.path.as_str().to_string())
        .collect();
    paths.sort();
    assert_eq!(paths, vec!["a.txt", "sub/b.txt"]);
    assert_eq!(
        reader
            .read(&cr_app::ports::RelPath::new("a.txt").unwrap())
            .unwrap(),
        b"a".to_vec()
    );
}

#[test]
fn packs_folder_into_gma() {
    let root = temp_dir("pack_gma");
    let input = input_dir(&root, "input");
    fs::write(input.join("a.txt"), b"a").unwrap();
    let out = root.join("out.gma");

    cr_cli::pack::run(input.to_str().unwrap(), "gma", out.to_str().unwrap()).unwrap();

    let reader = cr_package::gma::open(&out).unwrap();
    let paths: Vec<String> = reader
        .entries()
        .unwrap()
        .iter()
        .map(|e| e.path.as_str().to_string())
        .collect();
    assert_eq!(paths, vec!["a.txt"]);
}

#[test]
fn pack_empty_folder_is_error() {
    let root = temp_dir("pack_empty");
    let input = input_dir(&root, "input");
    let out = root.join("out.vpk");

    let err = cr_cli::pack::run(input.to_str().unwrap(), "vpk", out.to_str().unwrap()).unwrap_err();
    assert!(err.to_string().contains("no files"));
    assert!(!out.exists());
}

#[test]
fn pack_unknown_format_is_error() {
    let root = temp_dir("pack_bad_format");
    let input = input_dir(&root, "input");
    fs::write(input.join("a.txt"), b"a").unwrap();
    let out = root.join("out.bin");

    let err = cr_cli::pack::run(input.to_str().unwrap(), "zip", out.to_str().unwrap()).unwrap_err();
    assert!(err.to_string().contains("unsupported format"));
}

#[test]
fn pack_output_inside_input_is_error() {
    let root = temp_dir("pack_inside");
    let input = input_dir(&root, "input");
    fs::write(input.join("a.txt"), b"a").unwrap();
    let out = input.join("out.vpk");

    let err = cr_cli::pack::run(input.to_str().unwrap(), "vpk", out.to_str().unwrap()).unwrap_err();
    assert!(err.to_string().contains("inside"));
    assert!(!out.exists());
}

fn rgba_vtf_4x4_red() -> Vec<u8> {
    let mut d = vec![0u8; 80];
    d[0..4].copy_from_slice(b"VTF\0");
    d[4..8].copy_from_slice(&7u32.to_le_bytes());
    d[8..12].copy_from_slice(&2u32.to_le_bytes());
    d[12..16].copy_from_slice(&80u32.to_le_bytes());
    d[16..18].copy_from_slice(&4u16.to_le_bytes());
    d[18..20].copy_from_slice(&4u16.to_le_bytes());
    d[24..26].copy_from_slice(&1u16.to_le_bytes());
    d[52..56].copy_from_slice(&0i32.to_le_bytes()); // RGBA8888
    d[56] = 1;
    d[57..61].copy_from_slice(&(-1i32).to_le_bytes());
    d[63..65].copy_from_slice(&1u16.to_le_bytes());
    for _ in 0..16 {
        d.extend_from_slice(&[255, 0, 0, 255]);
    }
    d
}

#[test]
fn texture_writes_png() {
    let dir = temp_dir("texture");
    let vtf = dir.join("in.vtf");
    fs::write(&vtf, rgba_vtf_4x4_red()).unwrap();
    let png = dir.join("out.png");

    cr_cli::texture::run(vtf.to_str().unwrap(), png.to_str().unwrap()).unwrap();

    let bytes = fs::read(&png).unwrap();
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );
}
