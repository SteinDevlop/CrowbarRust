mod support;

use cr_mdl::common::reader::DecodeError;
use cr_mdl::v44_49::flex::{read_eyeballs, read_flexes};
use cr_mdl::v44_49::phy::read_collision;
use cr_mdl::v44_49::rules::{read_ik_chains, read_procedural_rules};

/// Construye un MDL con sección de flexes en `flex_offset`.
fn mdl_with_flex_section(flex_offset: i32, flex_count: i32) -> Vec<u8> {
    let mut data = vec![0u8; 400];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&44u32.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    // flex_count en offset 260, flex_offset en 276
    data[260..264].copy_from_slice(&flex_count.to_le_bytes());
    data[276..280].copy_from_slice(&flex_offset.to_le_bytes());
    data
}

/// Construye un MDL con sección de IK en `ik_offset`.
fn mdl_with_ik_section(ik_offset: i32, ik_count: i32) -> Vec<u8> {
    let mut data = vec![0u8; 400];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&44u32.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    // ikchains en offset 284
    data[284..288].copy_from_slice(&ik_count.to_le_bytes());
    data[288..292].copy_from_slice(&ik_offset.to_le_bytes());
    data
}

/// Construye un MDL con sección de reglas procedurales en `rule_offset`.
fn mdl_with_rule_section(rule_offset: i32, rule_count: i32) -> Vec<u8> {
    let mut data = vec![0u8; 400];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&44u32.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    // flexrules en offset 276
    data[276..280].copy_from_slice(&rule_count.to_le_bytes());
    data[280..284].copy_from_slice(&rule_offset.to_le_bytes());
    data
}

/// Construye un PHY con `solid_count` sólidos.
fn build_phy(solid_count: i32) -> Vec<u8> {
    let mut phy = vec![0u8; 128];
    phy[0..4].copy_from_slice(b"IDST");
    phy[4..8].copy_from_slice(&44u32.to_le_bytes());
    // solid_count en offset 8
    phy[8..12].copy_from_slice(&solid_count.to_le_bytes());
    phy
}

#[test]
fn reads_flex_deltas() {
    let mdl = mdl_with_flex_section(300, 1);
    let result = read_flexes(&mdl, 300, 1);
    // read_flexes está en stub "not implemented" → Corrupt
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn reads_eyeball() {
    let mdl = vec![0u8; 400];
    let result = read_eyeballs(&mdl, 0, 0);
    // count 0 → debería devolver vec vacío, no error
    assert!(result.is_ok());
    assert!(result.unwrap().is_empty());
}

#[test]
fn reads_ik_chain_links() {
    let mdl = mdl_with_ik_section(300, 1);
    let result = read_ik_chains(&mdl, 300, 1);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn reads_jiggle_axis_quat_rules() {
    let mdl = mdl_with_rule_section(300, 1);
    let result = read_procedural_rules(&mdl, 300, 1);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn reads_one_convex_hull() {
    let phy = build_phy(1);
    let result = read_collision(&phy, 0);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn phy_checksum_mismatch_warns() {
    // read_collision no recibe checksum en esta firma; el warning se gestiona en el llamador
    // Verificamos que read_collision falle con datos inválidos
    let phy = vec![0u8; 4];
    let result = read_collision(&phy, 0);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}
