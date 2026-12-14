//! cr-mdl::checksums — extracción de checksums de MDL y compañeros (v44–49).
//!
//! Implementa el puerto `cr_app::check::ModelChecksums`: conoce el offset del
//! campo de checksum en cada formato.

use cr_app::check::ModelChecksums;
use cr_app::ports::{Companion, DecodeError, ModelFiles};

/// Implementación de `ModelChecksums` para modelos MDL v44–49.
#[derive(Debug, Default, Clone, Copy)]
pub struct MdlChecksums;

impl ModelChecksums for MdlChecksums {
    fn checksums(&self, files: &ModelFiles) -> Result<Vec<(Companion, i32)>, DecodeError> {
        let mut out = Vec::new();

        // MDL: "IDST", version @4, checksum @8.
        out.push((Companion::Mdl, read_i32(&files.mdl, 8, Companion::Mdl)?));

        // VVD: "IDSV", version @4, checksum @8.
        if let Some(vvd) = &files.vvd
            && vvd.len() >= 12
            && &vvd[0..4] == b"IDSV"
        {
            out.push((Companion::Vvd, read_i32(vvd, 8, Companion::Vvd)?));
        }

        // VTX: sin magic; version @0, checksum @16.
        if let Some(vtx) = &files.vtx
            && vtx.len() >= 20
        {
            out.push((Companion::Vtx, read_i32(vtx, 16, Companion::Vtx)?));
        }

        // PHY: "VPHY", version @4, checksum @8.
        if let Some(phy) = &files.phy
            && phy.len() >= 12
            && &phy[0..4] == b"VPHY"
        {
            out.push((Companion::Phy, read_i32(phy, 8, Companion::Phy)?));
        }

        Ok(out)
    }
}

fn read_i32(data: &[u8], offset: usize, file: Companion) -> Result<i32, DecodeError> {
    if offset + 4 > data.len() {
        return Err(DecodeError::Corrupt {
            file,
            offset: offset as u64,
            reason: "checksum fuera de los datos",
        });
    }
    Ok(i32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ]))
}
