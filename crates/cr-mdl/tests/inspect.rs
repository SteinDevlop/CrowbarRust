use cr_app::inspect::ModelInspector;
use cr_app::ports::{ModelFiles, RelPath};
use cr_mdl::inspect::InspectMdl;

fn build_mdl() -> Vec<u8> {
    let mut data = vec![0u8; 700];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&48u32.to_le_bytes());
    data[8..12].copy_from_slice(&7i32.to_le_bytes());
    data[12..20].copy_from_slice(b"testmdl\0");
    data[156..160].copy_from_slice(&2i32.to_le_bytes()); // huesos
    data[160..164].copy_from_slice(&200i32.to_le_bytes());
    data[196..200].copy_from_slice(&3i32.to_le_bytes()); // secuencias
    data[204..208].copy_from_slice(&1i32.to_le_bytes()); // materiales
    data[208..212].copy_from_slice(&300i32.to_le_bytes());
    data[232..236].copy_from_slice(&2i32.to_le_bytes()); // bodyparts
    // Material: struct en 300, nombre relativo 44 -> cadena en 344
    data[300..304].copy_from_slice(&44i32.to_le_bytes());
    data[344..348].copy_from_slice(b"wood");
    data
}

/// VTX v7 con 1 bodypart, 1 modelo, 2 LODs con 6 y 12 índices.
///
/// Layout: cabecera 0..36, bodypart 36..44, modelo 44..52, LODs 52..76
/// (12 bytes cada uno), mallas 76..94 (9 bytes cada una), strip groups
/// 94..144 (25 bytes cada uno).
fn build_vtx() -> Vec<u8> {
    let mut vtx = vec![0u8; 144];
    vtx[0..4].copy_from_slice(&7i32.to_le_bytes()); // versión
    vtx[20..24].copy_from_slice(&2i32.to_le_bytes()); // numLODs
    vtx[28..32].copy_from_slice(&1i32.to_le_bytes()); // numBodyParts
    vtx[32..36].copy_from_slice(&36i32.to_le_bytes()); // bodyPartOffset

    // BodyPart @ 36
    vtx[36..40].copy_from_slice(&1i32.to_le_bytes()); // modelCount
    vtx[40..44].copy_from_slice(&8i32.to_le_bytes()); // modelOffset -> 44

    // Model @ 44
    vtx[44..48].copy_from_slice(&2i32.to_le_bytes()); // lodCount
    vtx[48..52].copy_from_slice(&8i32.to_le_bytes()); // lodOffset -> 52

    // ModelLod 0 @ 52
    vtx[52..56].copy_from_slice(&1i32.to_le_bytes()); // meshCount
    vtx[56..60].copy_from_slice(&24i32.to_le_bytes()); // meshOffset -> 76
    // ModelLod 1 @ 64
    vtx[64..68].copy_from_slice(&1i32.to_le_bytes()); // meshCount
    vtx[68..72].copy_from_slice(&21i32.to_le_bytes()); // meshOffset -> 85

    // Mesh 0 @ 76
    vtx[76..80].copy_from_slice(&1i32.to_le_bytes()); // stripGroupCount
    vtx[80..84].copy_from_slice(&18i32.to_le_bytes()); // stripGroupOffset -> 94
    // Mesh 1 @ 85
    vtx[85..89].copy_from_slice(&1i32.to_le_bytes()); // stripGroupCount
    vtx[89..93].copy_from_slice(&34i32.to_le_bytes()); // stripGroupOffset -> 119

    // StripGroup 0 @ 94: 6 índices -> 2 triángulos
    vtx[94 + 8..94 + 12].copy_from_slice(&6i32.to_le_bytes());
    // StripGroup 1 @ 119: 12 índices -> 4 triángulos
    vtx[119 + 8..119 + 12].copy_from_slice(&12i32.to_le_bytes());
    vtx
}

#[test]
fn summary_counts_header_and_triangles() {
    let files = ModelFiles {
        mdl: build_mdl(),
        vvd: None,
        vtx: Some(build_vtx()),
        phy: None,
        ani: None,
    };

    let summary = InspectMdl.summary(&files).unwrap();

    assert_eq!(summary.name, "testmdl");
    assert_eq!(summary.version, 48);
    assert_eq!(summary.checksum, 7);
    assert_eq!(summary.bones, 2);
    assert_eq!(summary.materials, 1);
    assert_eq!(summary.body_parts, 2);
    assert_eq!(summary.sequences, 3);
    assert_eq!(summary.triangles_per_lod, vec![2, 4]);
}

#[test]
fn summary_without_vtx_has_no_triangles() {
    let files = ModelFiles {
        mdl: build_mdl(),
        vvd: None,
        vtx: None,
        phy: None,
        ani: None,
    };

    let summary = InspectMdl.summary(&files).unwrap();
    assert!(summary.triangles_per_lod.is_empty());
}

#[test]
fn truncated_mdl_is_error() {
    let files = ModelFiles {
        mdl: vec![0u8; 20],
        vvd: None,
        vtx: None,
        phy: None,
        ani: None,
    };
    assert!(InspectMdl.summary(&files).is_err());
    let _ = RelPath::new("model.mdl");
}
