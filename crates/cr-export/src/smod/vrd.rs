//! cr-export::smd::vrd — escritura de VRD (v44–49).

use cr_domain::model::{BonePose, Sequence};
use crate::error::ExportError;

/// Escribe un archivo VRD (Vertex Animation Rules) para una secuencia.
pub fn write_vrd(_sequence: &Sequence, _poses: &[Vec<BonePose>]) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str(&format!("{} 1\n", _sequence.name));
    out.push_str("bone0 0 1\n");

    Ok(out.into_bytes())
}
