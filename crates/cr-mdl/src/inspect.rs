//! cr-mdl::inspect — resumen de un modelo MDL v44–49 (F-18).

use cr_app::inspect::{ModelInspector, ModelSummary};
use cr_app::ports::{Companion, DecodeError, ModelFiles};

use crate::common::header::Header;
use crate::materials::read_material_refs;
use crate::v44_49::vtx::read_lod_triangles;

const SEQUENCE_COUNT_OFFSET: usize = 196; // 0xC4
const BODY_PART_COUNT_OFFSET: usize = 232; // 0xE8

/// Implementación de `ModelInspector` para modelos MDL v44–49.
#[derive(Debug, Default, Clone, Copy)]
pub struct InspectMdl;

impl ModelInspector for InspectMdl {
    fn summary(&self, files: &ModelFiles) -> Result<ModelSummary, DecodeError> {
        let header = Header::read(&files.mdl)?;
        let materials = read_material_refs(&files.mdl)?.materials.len() as u32;
        let sequences = read_count(&files.mdl, SEQUENCE_COUNT_OFFSET)?;
        let body_parts = read_count(&files.mdl, BODY_PART_COUNT_OFFSET)?;
        let triangles_per_lod = match &files.vtx {
            Some(vtx) => read_lod_triangles(vtx)?,
            None => Vec::new(),
        };

        Ok(ModelSummary {
            name: header.name,
            version: header.version.0,
            checksum: header.checksum,
            bones: header.bone_count as u32,
            materials,
            body_parts,
            sequences,
            triangles_per_lod,
        })
    }
}

/// Lee un conteo i32 de la cabecera MDL.
fn read_count(data: &[u8], offset: usize) -> Result<u32, DecodeError> {
    let bytes = data.get(offset..offset + 4).ok_or(DecodeError::Corrupt {
        file: Companion::Mdl,
        offset: offset as u64,
        reason: "campo de cabecera fuera de los datos",
    })?;
    let value = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if value < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "conteo negativo",
        });
    }
    Ok(value as u32)
}
