//! cr-mdl::common::reader — cursor de lectura binaria con bounds checks.

use cr_domain::ids::MdlVersion;

/// Compañeros de un MDL que pueden leerse junto con él.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Companion {
    Mdl,
    Vvd,
    Vtx,
    Phy,
    Ani,
}

/// Errores de lectura binaria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    NotMdl,
    Unsupported(MdlVersion),
    Missing(Companion),
    Corrupt {
        file: Companion,
        offset: u64,
        reason: &'static str,
    },
    ChecksumMismatch(Companion),
}

/// Cursor de lectura sobre un slice de bytes, con bounds checks en cada acceso.
pub struct Cursor<'a> {
    data: &'a [u8],
    offset: u64,
    companion: Companion,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8], companion: Companion) -> Self {
        Self {
            data,
            offset: 0,
            companion,
        }
    }

    /// Mueve el cursor a un offset absoluto. Falla si queda fuera de los datos.
    pub fn at(&mut self, offset: u64) -> Result<&mut Self, DecodeError> {
        if offset as usize > self.data.len() {
            return Err(DecodeError::Corrupt {
                file: self.companion,
                offset,
                reason: "offset fuera de los datos",
            });
        }
        self.offset = offset;
        Ok(self)
    }

    pub fn i32(&mut self) -> Result<i32, DecodeError> {
        let bytes = self.read_bytes(4)?;
        Ok(i32::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn u16(&mut self) -> Result<u16, DecodeError> {
        let bytes = self.read_bytes(2)?;
        Ok(u16::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn u8(&mut self) -> Result<u8, DecodeError> {
        let bytes = self.read_bytes(1)?;
        Ok(bytes[0])
    }

    pub fn f32(&mut self) -> Result<f32, DecodeError> {
        let bytes = self.read_bytes(4)?;
        Ok(f32::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn vec3(&mut self) -> Result<[f32; 3], DecodeError> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }

    pub fn fixed_str(&mut self, len: usize) -> Result<String, DecodeError> {
        let bytes = self.read_bytes(len)?;
        let s = String::from_utf8_lossy(bytes);
        // quitar nulos finales
        let s = s.trim_end_matches('\0');
        Ok(s.to_string())
    }

    pub fn c_str(&mut self) -> Result<String, DecodeError> {
        let start = self.offset as usize;
        let end = self
            .data
            .iter()
            .enumerate()
            .skip(start)
            .find(|(_, b)| **b == 0)
            .map(|(i, _)| i)
            .unwrap_or(self.data.len());
        let bytes = &self.data[start..end];
        self.offset = end as u64 + 1;
        Ok(String::from_utf8_lossy(bytes).to_string())
    }

    /// Verifica que `value * item_size` no exceda los datos restantes.
    pub fn count(&mut self, value: i32, item_size: u64) -> Result<usize, DecodeError> {
        if value < 0 {
            return Err(DecodeError::Corrupt {
                file: self.companion,
                offset: self.offset,
                reason: "conteo negativo",
            });
        }
        let needed = (value as u64)
            .checked_mul(item_size)
            .ok_or(DecodeError::Corrupt {
                file: self.companion,
                offset: self.offset,
                reason: "desbordamiento en conteo",
            })?;
        if self.offset + needed > self.data.len() as u64 {
            return Err(DecodeError::Corrupt {
                file: self.companion,
                offset: self.offset,
                reason: "conteo excede los datos",
            });
        }
        Ok(value as usize)
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], DecodeError> {
        let start = self.offset as usize;
        let end = start + len;
        if end > self.data.len() {
            return Err(DecodeError::Corrupt {
                file: self.companion,
                offset: self.offset,
                reason: "lectura fuera de los datos",
            });
        }
        self.offset = end as u64;
        Ok(&self.data[start..end])
    }
}
