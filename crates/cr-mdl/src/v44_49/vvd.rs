//! cr-mdl::v44_49::vvd — lectura de vértices VVD y fixups (v44–49).

use crate::common::reader::{Companion, Cursor, DecodeError};
use cr_domain::ids::{BoneIndex, Checksum};
use cr_domain::math::{Vec2, Vec3};
use cr_domain::model::{Vertex, Weight};

const VVD_HEADER_SIZE: usize = 64;
const VERTEX_SIZE: usize = 48;
const FIXUP_SIZE: usize = 12;

pub fn read_vertices(vvd: &[u8], checksum: Checksum) -> Result<Vec<Vertex>, DecodeError> {
    if vvd.len() < VVD_HEADER_SIZE || &vvd[0..4] != b"IDSV" {
        return Err(DecodeError::Corrupt {
            file: Companion::Vvd,
            offset: 0,
            reason: "no es un VVD válido",
        });
    }

    let vvd_checksum = i32::from_le_bytes(vvd[8..12].try_into().unwrap());
    if vvd_checksum != checksum.0 {
        return Err(DecodeError::ChecksumMismatch(Companion::Vvd));
    }

    let mut cursor = Cursor::new(vvd, Companion::Vvd);
    cursor.at(12)?;
    let _lod_count = cursor.i32()?;
    cursor.at(16)?;
    let _lod_vertex_count: [i32; 8] = [
        cursor.i32()?,
        cursor.i32()?,
        cursor.i32()?,
        cursor.i32()?,
        cursor.i32()?,
        cursor.i32()?,
        cursor.i32()?,
        cursor.i32()?,
    ];
    let vertex_count = _lod_vertex_count[0] as usize;
    cursor.at(48)?;
    let fixup_count = cursor.i32()?;
    cursor.at(52)?;
    let fixup_offset = cursor.i32()?;
    cursor.at(56)?;
    let vertex_offset = cursor.i32()?;

    if vertex_offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Vvd,
            offset: 56,
            reason: "vertex offset negativo",
        });
    }
    let vertex_start = vertex_offset as usize;
    if vertex_start + vertex_count * VERTEX_SIZE > vvd.len() {
        return Err(DecodeError::Corrupt {
            file: Companion::Vvd,
            offset: vertex_start as u64,
            reason: "vértices exceden los datos",
        });
    }

    // Leer vértices fuente
    let mut source_vertices = Vec::with_capacity(vertex_count);
    for i in 0..vertex_count {
        let base = vertex_start + i * VERTEX_SIZE;
        let mut vc = Cursor::new(&vvd[base..], Companion::Vvd);
        vc.at(0)?;

        // Layout del vértice VVD (48 bytes):
        // [0..12]: weights[3] f32
        // [12..15]: bones[3] u8
        // [15]: numBones u8
        // [16..28]: pos Vec3
        // [28..40]: normal Vec3
        // [40..48]: uv Vec2

        vc.at(0)?;
        let w0 = vc.f32()?;
        let w1 = vc.f32()?;
        let w2 = vc.f32()?;
        vc.at(12)?;
        let b0 = vc.u8()?;
        let b1 = vc.u8()?;
        let b2 = vc.u8()?;
        vc.at(16)?;
        let pos = Vec3 {
            x: vc.f32()?,
            y: vc.f32()?,
            z: vc.f32()?,
        };
        vc.at(28)?;
        let normal = Vec3 {
            x: vc.f32()?,
            y: vc.f32()?,
            z: vc.f32()?,
        };
        vc.at(40)?;
        let uv = Vec2 {
            u: vc.f32()?,
            v: vc.f32()?,
        };

        let bone_values = [b0, b1, b2];
        let weight_values = [w0, w1, w2];
        let mut vertex_weights = Vec::new();
        let num_bones = vvd[base + 15] as usize;
        for j in 0..num_bones.min(3) {
            vertex_weights.push(Weight {
                bone: BoneIndex(bone_values[j] as usize),
                value: weight_values[j],
            });
        }

        source_vertices.push(Vertex {
            position: pos,
            normal,
            uv,
            weights: vertex_weights,
        });
    }

    // Leer fixups y aplicarlos en orden de tabla (destino acumulativo)
    let mut fixups = Vec::new();
    if fixup_offset >= 0 && fixup_count > 0 {
        let fixup_start = fixup_offset as usize;
        if fixup_start + fixup_count as usize * FIXUP_SIZE > vvd.len() {
            return Err(DecodeError::Corrupt {
                file: Companion::Vvd,
                offset: fixup_start as u64,
                reason: "fixups exceden los datos",
            });
        }
        for i in 0..fixup_count as usize {
            let base = fixup_start + i * FIXUP_SIZE;
            let lod = i32::from_le_bytes(vvd[base..base + 4].try_into().unwrap());
            let source_vertex = i32::from_le_bytes(vvd[base + 4..base + 8].try_into().unwrap());
            let count = i32::from_le_bytes(vvd[base + 8..base + 12].try_into().unwrap());
            fixups.push((lod, source_vertex, count));
        }
    }

    // Para LOD 0: aplicar todos los fixups con lod >= 0 en orden de tabla,
    // destino acumulativo empezando en 0.
    let mut output = Vec::with_capacity(vertex_count);
    for (lod, source_vertex, count) in &fixups {
        if *lod < 0 {
            continue;
        }
        if *source_vertex < 0 {
            return Err(DecodeError::Corrupt {
                file: Companion::Vvd,
                offset: 0,
                reason: "sourceVertex negativo",
            });
        }
        let sv = *source_vertex as usize;
        let cnt = *count as usize;
        if sv + cnt > source_vertices.len() {
            return Err(DecodeError::Corrupt {
                file: Companion::Vvd,
                offset: 0,
                reason: "fixup referencia vértice fuera de rango",
            });
        }
        for j in 0..cnt {
            output.push(source_vertices[sv + j].clone());
        }
    }

    // Si no hay fixups, devolver los vértices fuente tal cual
    if fixups.is_empty() {
        Ok(source_vertices)
    } else {
        Ok(output)
    }
}
