//! cr-mdl::common::header — lectura de la cabecera MDL (v44–49).

use crate::common::reader::{Companion, Cursor, DecodeError};
use cr_domain::ids::MdlVersion;

/// Cabecera MDL (IDST).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub version: MdlVersion,
    pub checksum: i32,
    pub name: String,
    pub length: i32,
    pub static_prop: bool,
    pub bone_count: i32,
    pub bone_offset: i32,
}

impl Header {
    pub fn read(data: &[u8]) -> Result<Self, DecodeError> {
        if data.len() < 8 || &data[0..4] != b"IDST" {
            return Err(DecodeError::NotMdl);
        }

        let mut cursor = Cursor::new(data, Companion::Mdl);
        cursor.at(4)?;
        let version = MdlVersion(cursor.i32()? as u32);
        let checksum = cursor.i32()?;
        cursor.at(12)?;
        let name = cursor.fixed_str(64)?;
        cursor.at(76)?;
        let length = cursor.i32()?;
        // eye/illum/hull/view en 80–151 (saltados)
        cursor.at(152)?;
        let flags = cursor.i32()?;
        let static_prop = flags & 1 != 0;
        cursor.at(156)?;
        let bone_count = cursor.i32()?;
        if bone_count < 0 {
            return Err(DecodeError::Corrupt {
                file: Companion::Mdl,
                offset: 156,
                reason: "bone count negativo",
            });
        }
        if bone_count as u64 * 216 > data.len() as u64 {
            return Err(DecodeError::Corrupt {
                file: Companion::Mdl,
                offset: 156,
                reason: "bone count excede los datos",
            });
        }
        cursor.at(160)?;
        let bone_offset = cursor.i32()?;
        if bone_offset < 0 {
            return Err(DecodeError::Corrupt {
                file: Companion::Mdl,
                offset: 160,
                reason: "bone offset negativo",
            });
        }

        Ok(Self {
            version,
            checksum,
            name,
            length,
            static_prop,
            bone_count,
            bone_offset,
        })
    }
}
