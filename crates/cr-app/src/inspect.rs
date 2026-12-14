//! cr-app::inspect — caso de uso: resumen de un modelo (F-18).
//!
//! `InspectModel` carga el MDL y sus compañeros y pide al puerto
//! `ModelInspector` los conteos que resumen el modelo.

use serde::Serialize;

use crate::decompile::{DecompileError, load_model_files};
use crate::ports::{DecodeError, ModelFiles, ModelSource, RelPath};

/// Resumen de un modelo para el inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModelSummary {
    pub name: String,
    pub version: u32,
    pub checksum: i32,
    pub bones: u32,
    pub materials: u32,
    pub body_parts: u32,
    pub sequences: u32,
    pub triangles_per_lod: Vec<u32>,
}

/// Puerto: extrae el resumen de un modelo y sus compañeros.
///
/// Lo implementan los adaptadores de formato (`cr-mdl`); `cr-app` no conoce
/// los layouts binarios.
pub trait ModelInspector: Send + Sync {
    fn summary(&self, files: &ModelFiles) -> Result<ModelSummary, DecodeError>;
}

/// Caso de uso: inspeccionar un modelo.
pub struct InspectModel<'a> {
    pub inspector: &'a dyn ModelInspector,
}

impl<'a> InspectModel<'a> {
    /// Devuelve el resumen de `mdl` leído desde `source`.
    pub fn execute(
        &self,
        source: &dyn ModelSource,
        mdl: &RelPath,
    ) -> Result<ModelSummary, DecompileError> {
        let files = load_model_files(source, mdl).map_err(DecompileError::Store)?;
        self.inspector
            .summary(&files)
            .map_err(DecompileError::Decode)
    }
}
