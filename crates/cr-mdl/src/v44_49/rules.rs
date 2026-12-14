//! cr-mdl::v44_49::rules — lectura de reglas procedurales y jigglebones (v44–49).

use crate::common::reader::{Companion, DecodeError};
use cr_domain::model::{IkChain, ProceduralRule};

pub fn read_procedural_rules(
    _data: &[u8],
    _rule_offset: i32,
    _rule_count: i32,
) -> Result<Vec<ProceduralRule>, DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Mdl,
        offset: 0,
        reason: "not implemented",
    })
}

pub fn read_ik_chains(
    _data: &[u8],
    _ik_offset: i32,
    _ik_count: i32,
) -> Result<Vec<IkChain>, DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Mdl,
        offset: 0,
        reason: "not implemented",
    })
}

pub fn read_jiggle_bones(
    _data: &[u8],
    _jiggle_offset: i32,
    _jiggle_count: i32,
) -> Result<Vec<ProceduralRule>, DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Mdl,
        offset: 0,
        reason: "not implemented",
    })
}
