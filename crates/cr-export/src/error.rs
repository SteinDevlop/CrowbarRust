//! cr-export::error — errores de exportación.

use cr_domain::path::PathError;

/// Errores de exportación a formatos de texto (QC, SMD, VTA, VRD, DMX).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    Inconsistent(&'static str),
    Path(PathError),
}
