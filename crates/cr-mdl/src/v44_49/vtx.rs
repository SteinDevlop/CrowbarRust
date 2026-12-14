//! cr-mdl::v44_49::vtx — lectura de archivos VTX (v44–49).
//!
//! F-18: cuenta los triángulos por LOD recorriendo bodyparts, modelos, LODs,
//! mallas y strip groups (v7, `optimize.h` de Source 2007). Cada strip group
//! aporta `indexCount / 3` triángulos al LOD. Los campos `*Offset` son
//! desplazamientos en bytes desde el inicio de la entrada padre (no índices
//! de array con stride).

use crate::common::reader::{Companion, DecodeError};
use cr_domain::model::{Lod, Mesh};

const HEADER_SIZE: usize = 36;
const BODY_PART_SIZE: usize = 8;
const MODEL_SIZE: usize = 8;
const MODEL_LOD_SIZE: usize = 12;
const MESH_SIZE: usize = 9;
const STRIP_GROUP_SIZE: usize = 25;

pub fn read_vtx(_vtx: &[u8]) -> Result<(Vec<Lod>, Vec<Mesh>), DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Vtx,
        offset: 0,
        reason: "not implemented",
    })
}

/// Cuenta los triángulos por LOD de un VTX v7.
///
/// Recorre bodyparts → modelos → LODs → mallas → strip groups. Cada
/// strip group aporta `indexCount / 3` triángulos al LOD. Los campos
/// `*Offset` son desplazamientos en bytes desde el inicio de la entrada
/// padre (no índices de array con stride).
pub fn read_lod_triangles(vtx: &[u8]) -> Result<Vec<u32>, DecodeError> {
    if vtx.len() < HEADER_SIZE {
        return Err(corrupt(0, "cabecera VTX incompleta"));
    }

    let lod_count = read_i32(vtx, 20)?;
    let body_part_count = read_i32(vtx, 28)?;
    let body_part_offset = read_i32(vtx, 32)?;

    if lod_count <= 0 || lod_count > 8 {
        return Err(corrupt(20, "conteo de LOD inválido"));
    }
    if body_part_count < 0 || (body_part_count > 0 && body_part_offset < 0) {
        return Err(corrupt(28, "bodyparts VTX inválidos"));
    }

    let mut triangles = vec![0u32; lod_count as usize];
    if body_part_count == 0 {
        return Ok(triangles);
    }

    let body_parts_start = body_part_offset as usize;
    for body_part in 0..body_part_count as usize {
        let bp_entry = body_parts_start + body_part * BODY_PART_SIZE;
        let model_count = read_i32(vtx, bp_entry)?;
        let model_offset = read_i32(vtx, bp_entry + 4)?;
        if model_count < 0 || (model_count > 0 && model_offset < 0) {
            return Err(corrupt(bp_entry as u64, "modelos de bodypart inválidos"));
        }
        let models_start = bp_entry + model_offset as usize;

        for model in 0..model_count as usize {
            let m_entry = models_start + model * MODEL_SIZE;
            let model_lod_count = read_i32(vtx, m_entry)?;
            let lod_offset = read_i32(vtx, m_entry + 4)?;
            if model_lod_count < 0 || (model_lod_count > 0 && lod_offset < 0) {
                return Err(corrupt(m_entry as u64, "LODs del modelo inválidos"));
            }
            let lods_start = m_entry + lod_offset as usize;

            for lod in 0..model_lod_count as usize {
                if lod >= triangles.len() {
                    break;
                }
                let l_entry = lods_start + lod * MODEL_LOD_SIZE;
                let mesh_count = read_i32(vtx, l_entry)?;
                let mesh_offset = read_i32(vtx, l_entry + 4)?;
                if mesh_count < 0 || (mesh_count > 0 && mesh_offset < 0) {
                    return Err(corrupt(l_entry as u64, "mallas del LOD inválidas"));
                }
                let meshes_start = l_entry + mesh_offset as usize;

                for mesh in 0..mesh_count as usize {
                    let mesh_entry = meshes_start + mesh * MESH_SIZE;
                    let group_count = read_i32(vtx, mesh_entry)?;
                    let group_offset = read_i32(vtx, mesh_entry + 4)?;
                    if group_count < 0 || (group_count > 0 && group_offset < 0) {
                        return Err(corrupt(mesh_entry as u64, "strip groups inválidos"));
                    }
                    let groups_start = mesh_entry + group_offset as usize;

                    for group in 0..group_count as usize {
                        let g_entry = groups_start + group * STRIP_GROUP_SIZE;
                        let index_count = read_i32(vtx, g_entry + 8)?;
                        if index_count < 0 {
                            return Err(corrupt((g_entry + 8) as u64, "indexCount negativo"));
                        }
                        triangles[lod] += (index_count as u32) / 3;
                    }
                }
            }
        }
    }

    Ok(triangles)
}

fn read_i32(data: &[u8], offset: usize) -> Result<i32, DecodeError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| corrupt(offset as u64, "offset desbordado"))?;
    let bytes = data
        .get(offset..end)
        .ok_or_else(|| corrupt(offset as u64, "campo fuera de los datos"))?;
    Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn corrupt(offset: u64, reason: &'static str) -> DecodeError {
    DecodeError::Corrupt {
        file: Companion::Vtx,
        offset,
        reason,
    }
}
