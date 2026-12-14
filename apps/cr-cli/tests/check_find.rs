use std::fs;

use cr_app::check::Finding;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cr-cli-check-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// MDL mínimo con un material "wood" en la carpeta "models/props".
fn mdl_with_wood() -> Vec<u8> {
    let mut data = vec![0u8; 420];
    data[0..4].copy_from_slice(b"IDST");
    let texture_offset = 220usize;
    data[204..208].copy_from_slice(&1i32.to_le_bytes()); // numtextures
    data[208..212].copy_from_slice(&(texture_offset as i32).to_le_bytes());
    data[212..216].copy_from_slice(&1i32.to_le_bytes()); // numcdtextures
    data[216..220].copy_from_slice(&308i32.to_le_bytes());
    let name_off = (320usize - texture_offset) as i32;
    data[texture_offset..texture_offset + 4].copy_from_slice(&name_off.to_le_bytes());
    data[308..312].copy_from_slice(&400i32.to_le_bytes());
    data[320..326].copy_from_slice(b"wood\0\0");
    data[400..413].copy_from_slice(b"models/props\0");
    data
}

fn setup_game(name: &str, with_texture: bool) -> std::path::PathBuf {
    let dir = temp_dir(name);
    fs::create_dir_all(dir.join("materials/models/props")).unwrap();
    fs::write(
        dir.join("materials/models/props/wood.vmt"),
        "\"VertexLitGeneric\" { \"$basetexture\" \"models/props/wood\" }",
    )
    .unwrap();
    if with_texture {
        fs::write(dir.join("materials/models/props/wood.vtf"), b"vtf").unwrap();
    }
    fs::write(dir.join("model.mdl"), mdl_with_wood()).unwrap();
    dir
}

#[test]
fn check_reports_missing_texture() {
    let dir = setup_game("missing_texture", false);
    let findings = cr_cli::check::run(dir.to_str().unwrap(), "model.mdl").unwrap();
    assert_eq!(
        findings,
        vec![Finding::MissingTexture {
            material: "materials/models/props/wood.vmt".to_string(),
            texture: "materials/models/props/wood.vtf".to_string(),
        }]
    );
}

#[test]
fn check_passes_when_texture_exists() {
    let dir = setup_game("present", true);
    let findings = cr_cli::check::run(dir.to_str().unwrap(), "model.mdl").unwrap();
    assert!(findings.is_empty());
}

#[test]
fn find_locates_existing_file() {
    let dir = temp_dir("find");
    fs::create_dir_all(dir.join("materials")).unwrap();
    fs::write(dir.join("materials/wood.vtf"), b"x").unwrap();

    let paths = cr_cli::find::run(dir.to_str().unwrap(), "materials/wood.vtf").unwrap();
    assert_eq!(paths.len(), 1);
    assert!(paths[0].replace('\\', "/").ends_with("materials/wood.vtf"));

    let none = cr_cli::find::run(dir.to_str().unwrap(), "materials/nope.vtf").unwrap();
    assert!(none.is_empty());
}
