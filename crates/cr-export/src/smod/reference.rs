//! cr-export::smd::reference — escritura de SMD de referencia (v44–49).

use cr_domain::model::Model;
use crate::error::ExportError;

/// Escribe un SMD de referencia (pose de enlace) para un modelo.
pub fn write_reference_smd(model: &Model) -> Result<Vec<u8>, ExportError> {
    let _ = model;
    Err(ExportError::Inconsistent("not implemented"))
}
