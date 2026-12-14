//! cr-mdl::materials — extrae las referencias de material de un MDL (v44–49).
//!
//! Implementa el puerto `cr_app::check::ModelMaterials` leyendo los campos de
//! la cabecera: `numtextures`/`textureindex` (0xCC/0xD0) y
//! `numcdtextures`/`cdtextureindex` (0xD4/0xD8). Cada `mstudiotexture_t` ocupa
//! 44 bytes y su nombre está en un offset relativo a la estructura; cada
//! cdtexture es un offset absoluto a una cadena terminada en NUL.

use cr_app::check::{MaterialRefs, ModelMaterials};
use cr_app::ports::{Companion, DecodeError};

const HEADER_MATERIAL_END: usize = 220;
const TEXTURE_STRUCT_SIZE: usize = 44;

/// Implementación de `ModelMaterials` para modelos MDL v44–49.
#[derive(Debug, Default, Clone, Copy)]
pub struct MdlMaterials;

impl ModelMaterials for MdlMaterials {
    fn materials(&self, mdl: &[u8]) -> Result<MaterialRefs, DecodeError> {
        read_material_refs(mdl)
    }
}

/// Lee las carpetas `$cdmaterials` y los nombres de material del MDL.
pub fn read_material_refs(data: &[u8]) -> Result<MaterialRefs, DecodeError> {
    if data.len() < HEADER_MATERIAL_END {
        return Err(corrupt(0, "cabecera de materiales incompleta"));
    }
    if &data[0..4] != b"IDST" {
        return Err(DecodeError::NotMdl);
    }

    let texture_count = read_i32(data, 204)?;
    let texture_offset = read_i32(data, 208)?;
    let path_count = read_i32(data, 212)?;
    let path_offset = read_i32(data, 216)?;

    if texture_count < 0 || path_count < 0 {
        return Err(corrupt(204, "conteo de materiales negativo"));
    }
    if texture_count > 0 && texture_offset < 0 {
        return Err(corrupt(208, "offset de materiales negativo"));
    }
    if path_count > 0 && path_offset < 0 {
        return Err(corrupt(216, "offset de cdtextures negativo"));
    }

    let mut materials = Vec::with_capacity(texture_count as usize);
    for i in 0..texture_count as usize {
        let base = texture_offset as usize + i * TEXTURE_STRUCT_SIZE;
        let name_offset = read_i32(data, base)?;
        if name_offset < 0 {
            return Err(corrupt(base as u64, "offset de nombre negativo"));
        }
        let string_start = base + name_offset as usize;
        materials.push(normalize(&read_cstring(data, string_start)?));
    }

    let mut dirs = Vec::with_capacity(path_count as usize);
    for i in 0..path_count as usize {
        let entry = path_offset as usize + i * 4;
        let string_offset = read_i32(data, entry)?;
        if string_offset == 0 {
            continue;
        }
        if string_offset < 0 {
            return Err(corrupt(entry as u64, "offset de cdtexture negativo"));
        }
        dirs.push(normalize(&read_cstring(data, string_offset as usize)?));
    }

    Ok(MaterialRefs { dirs, materials })
}

fn normalize(raw: &str) -> String {
    raw.replace('\\', "/").trim().to_string()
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

fn read_cstring(data: &[u8], offset: usize) -> Result<String, DecodeError> {
    if offset >= data.len() {
        return Err(corrupt(offset as u64, "cadena fuera de los datos"));
    }
    let slice = &data[offset..];
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    Ok(String::from_utf8_lossy(&slice[..end]).into_owned())
}

fn corrupt(offset: u64, reason: &'static str) -> DecodeError {
    DecodeError::Corrupt {
        file: Companion::Mdl,
        offset,
        reason,
    }
}
