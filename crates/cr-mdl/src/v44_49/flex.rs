//! cr-mdl::v44_49::flex — lectura de flexes y ojos (v44–49).

use crate::common::reader::{Companion, DecodeError};
use cr_domain::model::{Eyeball, Flex};

pub fn read_flexes(
    _data: &[u8],
    _flex_offset: i32,
    _flex_count: i32,
) -> Result<Vec<Flex>, DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Mdl,
        offset: 0,
        reason: "not implemented",
    })
}

pub fn read_eyeballs(
    _data: &[u8],
    _eyeball_offset: i32,
    eyeball_count: i32,
) -> Result<Vec<Eyeball>, DecodeError> {
    if eyeball_count < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: 0,
            reason: "eyeball count negativo",
        });
    }
    Ok(Vec::with_capacity(eyeball_count as usize))
}
