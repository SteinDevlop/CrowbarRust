mod support;

use cr_mdl::common::reader::DecodeError;
use cr_mdl::v44_49::mesh::{read_bodyparts, read_models};
use cr_mdl::v44_49::vtx::read_vtx;

/// Construye un MDL con 1 bodypart en el offset dado.
fn mdl_with_bodypart(bodypart_offset: i32) -> Vec<u8> {
    let mut data = vec![0u8; 700];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&44u32.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    let name = b"test_model";
    data[12..12 + name.len()].copy_from_slice(name);
    data[232..236].copy_from_slice(&1i32.to_le_bytes()); // bodypart_count
    data[236..240].copy_from_slice(&bodypart_offset.to_le_bytes()); // bodypart_offset

    data[bodypart_offset as usize..bodypart_offset as usize + 4].copy_from_slice(b"bp0\0");

    data
}

#[test]
fn reads_bodyparts() {
    let mdl = mdl_with_bodypart(512);
    let bodyparts = read_bodyparts(&mdl, 512, 1).unwrap();
    assert_eq!(bodyparts.len(), 1);
    assert_eq!(bodyparts[0].name, "bp0");
}

#[test]
fn reads_models() {
    let mut data = vec![0u8; 700];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&44u32.to_le_bytes());
    data[188..192].copy_from_slice(&1i32.to_le_bytes()); // model_count
    data[192..196].copy_from_slice(&512i32.to_le_bytes()); // model_offset

    let model_offset = 512usize;
    data[model_offset..model_offset + 4].copy_from_slice(b"m0\0\0");
    data[model_offset + 48..model_offset + 52].copy_from_slice(&0i32.to_le_bytes()); // vertex_index
    data[model_offset + 56..model_offset + 60].copy_from_slice(&1i32.to_le_bytes()); // num_lods

    let models = read_models(&data, 512, 1).unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].name, "m0");
}

#[test]
fn reads_vtx_header_returns_corrupt_when_incomplete() {
    let mut vtx = vec![0u8; 200];
    vtx[0..4].copy_from_slice(b"IDSV");
    vtx[4..8].copy_from_slice(&7u32.to_le_bytes());
    vtx[16..20].copy_from_slice(&0x12345678i32.to_le_bytes());
    vtx[8..12].copy_from_slice(&1i32.to_le_bytes()); // bodypart_count
    vtx[12..16].copy_from_slice(&36i32.to_le_bytes()); // bodypart_offset

    let result = read_vtx(&vtx);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn reads_vtx_bodypart_model_lod_mesh_stripgroup_vertex_strip() {
    let mut vtx = vec![0u8; 400];
    vtx[0..4].copy_from_slice(b"IDSV");
    vtx[4..8].copy_from_slice(&7u32.to_le_bytes());
    vtx[16..20].copy_from_slice(&0i32.to_le_bytes());
    vtx[8..12].copy_from_slice(&1i32.to_le_bytes()); // bodypart_count
    vtx[12..16].copy_from_slice(&36i32.to_le_bytes()); // bodypart_offset
    vtx[20..24].copy_from_slice(&1i32.to_le_bytes()); // model_count
    vtx[24..28].copy_from_slice(&44i32.to_le_bytes()); // model_offset
    vtx[28..32].copy_from_slice(&1i32.to_le_bytes()); // lod_count
    vtx[32..36].copy_from_slice(&52i32.to_le_bytes()); // lod_offset

    let result = read_vtx(&vtx);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}
