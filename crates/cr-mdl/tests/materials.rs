use cr_app::check::ModelMaterials;
use cr_mdl::materials::{MdlMaterials, read_material_refs};

fn build_mdl() -> Vec<u8> {
    let mut data = vec![0u8; 420];
    data[0..4].copy_from_slice(b"IDST");
    let texture_offset = 220usize;
    let struct1 = texture_offset + 44;

    data[204..208].copy_from_slice(&2i32.to_le_bytes()); // numtextures
    data[208..212].copy_from_slice(&(texture_offset as i32).to_le_bytes());
    data[212..216].copy_from_slice(&1i32.to_le_bytes()); // numcdtextures
    data[216..220].copy_from_slice(&308i32.to_le_bytes());

    let name0_off = (320usize - texture_offset) as i32;
    let name1_off = (340usize - struct1) as i32;
    data[texture_offset..texture_offset + 4].copy_from_slice(&name0_off.to_le_bytes());
    data[struct1..struct1 + 4].copy_from_slice(&name1_off.to_le_bytes());

    data[308..312].copy_from_slice(&400i32.to_le_bytes());
    data[320..325].copy_from_slice(b"wood\0");
    data[340..346].copy_from_slice(b"metal\0");
    data[400..413].copy_from_slice(b"models/props\0");
    data
}

#[test]
fn reads_dirs_and_material_names() {
    let data = build_mdl();
    let refs = MdlMaterials.materials(&data).unwrap();
    assert_eq!(refs.dirs, vec!["models/props".to_string()]);
    assert_eq!(
        refs.materials,
        vec!["wood".to_string(), "metal".to_string()]
    );
}

#[test]
fn truncated_header_is_corrupt() {
    assert!(read_material_refs(&[0u8; 100]).is_err());
}
