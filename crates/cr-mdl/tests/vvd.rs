use cr_domain::ids::Checksum;
use cr_mdl::common::reader::Companion;
use cr_mdl::common::reader::DecodeError;
use cr_mdl::v44_49::vvd::read_vertices;

/// Construye un buffer VVD sintético con `vertex_count` vértices.
/// Cada vértice i tiene posición (i as f32, 0.0, 0.0) para poder identificarlo.
fn build_vvd(
    version: u32,
    checksum: i32,
    vertex_count: u32,
    vertex_offset: u32,
    fixups: &[(i32, i32, i32)],
    fixup_offset: u32,
) -> Vec<u8> {
    let fixup_count = fixups.len() as i32;
    let size = 64
        .max((fixup_offset as usize) + (fixup_count as usize * 12))
        .max((vertex_offset as usize) + (vertex_count as usize * 48));
    let mut data = vec![0u8; size];

    // Cabecera 64 bytes
    data[0..4].copy_from_slice(b"IDSV");
    data[4..8].copy_from_slice(&version.to_le_bytes());
    data[8..12].copy_from_slice(&checksum.to_le_bytes());
    data[12..16].copy_from_slice(&1u32.to_le_bytes()); // lodCount = 1
    // lodVertexCount[8]: LOD 0 = vertex_count, resto 0
    data[16..20].copy_from_slice(&vertex_count.to_le_bytes());
    data[48..52].copy_from_slice(&fixup_count.to_le_bytes());
    data[52..56].copy_from_slice(&(fixup_offset as i32).to_le_bytes());
    data[56..60].copy_from_slice(&(vertex_offset as i32).to_le_bytes());
    data[60..64].copy_from_slice(&0i32.to_le_bytes()); // tangentOffset

    // Fixups
    for (i, (lod, source_vertex, count)) in fixups.iter().enumerate() {
        let base = fixup_offset as usize + i * 12;
        data[base..base + 4].copy_from_slice(&lod.to_le_bytes());
        data[base + 4..base + 8].copy_from_slice(&source_vertex.to_le_bytes());
        data[base + 8..base + 12].copy_from_slice(&count.to_le_bytes());
    }

    // Vértices: weights[3]=0, bones[3]=0, numBones=0, pos=(i,0,0), normal=(0,0,0), uv=(0,0)
    for i in 0..vertex_count {
        let base = vertex_offset as usize + (i as usize) * 48;
        data[base + 16..base + 20].copy_from_slice(&(i as f32).to_le_bytes()); // pos.x
        // pos.y, pos.z ya son 0
        // normal, uv ya son 0
    }

    data
}

fn f32_bytes(v: f32) -> [u8; 4] {
    v.to_le_bytes()
}

#[test]
fn reads_weights_and_uv() {
    // Un vértice con pesos y UV no nulos
    let mut data = build_vvd(44, 0, 1, 64, &[], 64 + 48);
    // Sobrescribir el vértice 0 con datos específicos
    let v0 = 64;
    data[v0..v0 + 4].copy_from_slice(&f32_bytes(0.5f32)); // weights[0]
    data[v0 + 4..v0 + 8].copy_from_slice(&f32_bytes(0.3f32)); // weights[1]
    data[v0 + 8..v0 + 12].copy_from_slice(&f32_bytes(0.2f32)); // weights[2]
    data[v0 + 12] = 1; // bones[0]
    data[v0 + 15] = 1; // numBones
    data[v0 + 40..v0 + 44].copy_from_slice(&f32_bytes(0.7f32)); // uv.u
    data[v0 + 44..v0 + 48].copy_from_slice(&f32_bytes(0.9f32)); // uv.v

    let vertices = read_vertices(&data, Checksum(0)).unwrap();
    assert_eq!(vertices.len(), 1);
    assert_eq!(vertices[0].weights.len(), 1);
    assert_eq!(vertices[0].weights[0].value, 0.5);
    assert_eq!(vertices[0].uv.u, 0.7);
    assert_eq!(vertices[0].uv.v, 0.9);
}

#[test]
fn applies_fixups_in_table_order() {
    // 4 vértices fuente, fixups [(1,2,2),(0,0,2)] → output [2,3,0,1]
    let data = build_vvd(44, 0, 4, 64, &[(1, 2, 2), (0, 0, 2)], 64 + 4 * 48);

    let vertices = read_vertices(&data, Checksum(0)).unwrap();
    assert_eq!(vertices.len(), 4);
    // Índices fuente: 2, 3, 0, 1
    assert_eq!(vertices[0].position.x, 2.0);
    assert_eq!(vertices[1].position.x, 3.0);
    assert_eq!(vertices[2].position.x, 0.0);
    assert_eq!(vertices[3].position.x, 1.0);
}

#[test]
fn fixup_out_of_range_is_corrupt() {
    // Fixup que referencia vértice 5 pero solo hay 3 vértices
    let data = build_vvd(44, 0, 3, 64, &[(0, 5, 1)], 64 + 3 * 48);

    let result = read_vertices(&data, Checksum(0));
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn checksum_mismatch() {
    let data = build_vvd(44, 0, 1, 64, &[], 64 + 48);

    let result = read_vertices(&data, Checksum(999));
    assert!(matches!(
        result,
        Err(DecodeError::ChecksumMismatch(Companion::Vvd))
    ));
}
