//! cr-mdl::v44_49::mesh — lectura de bodyparts y modelos MDL (v44–49).

use crate::common::reader::{Companion, Cursor, DecodeError};
use cr_domain::model::{BodyModel, BodyPart};

const BODYPART_SIZE: usize = 16;
const MODEL_SIZE: usize = 148;

pub fn read_bodyparts(data: &[u8], offset: i32, count: i32) -> Result<Vec<BodyPart>, DecodeError> {
    if offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "bodypart offset negativo",
        });
    }
    let start = offset as usize;
    if start + count as usize * BODYPART_SIZE > data.len() {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: start as u64,
            reason: "bodyparts exceden los datos",
        });
    }

    let mut bodyparts = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let base = start + i * BODYPART_SIZE;
        let mut cursor = Cursor::new(&data[base..], Companion::Mdl);
        cursor.at(0)?;
        let name = cursor.c_str()?;
        bodyparts.push(BodyPart {
            name,
            models: Vec::new(),
        });
    }

    Ok(bodyparts)
}

pub fn read_models(data: &[u8], offset: i32, count: i32) -> Result<Vec<BodyModel>, DecodeError> {
    if offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "model offset negativo",
        });
    }
    let start = offset as usize;
    if start + count as usize * MODEL_SIZE > data.len() {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: start as u64,
            reason: "modelos exceden los datos",
        });
    }

    let mut models = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let base = start + i * MODEL_SIZE;
        let mut cursor = Cursor::new(&data[base..], Companion::Mdl);
        cursor.at(0)?;
        let name = cursor.c_str()?;
        cursor.at(48)?;
        let _vertex_index = cursor.i32()?;
        cursor.at(56)?;
        let num_lods = cursor.i32()?;

        models.push(BodyModel {
            name,
            lods: Vec::with_capacity(num_lods.max(0) as usize),
        });
    }

    Ok(models)
}
