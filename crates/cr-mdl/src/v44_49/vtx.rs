//! cr-mdl::v44_49::vtx — lectura de archivos VTX (v44–49).

use crate::common::reader::{Companion, DecodeError};
use cr_domain::model::{Lod, Mesh};

pub fn read_vtx(_vtx: &[u8]) -> Result<(Vec<Lod>, Vec<Mesh>), DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Vtx,
        offset: 0,
        reason: "not implemented",
    })
}
