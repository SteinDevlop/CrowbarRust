//! cr-app::check — caso de uso: revisar un modelo (F-15).
//!
//! Compara los checksums de los archivos compañeros (VVD, VTX, PHY) con el
//! del MDL antes de decodificar, para informar todos los desajustes a la vez.

use crate::decompile::{DecompileError, load_model_files};
use crate::ports::{Companion, DecodeError, ModelFiles, ModelSource, RelPath};

/// Hallazgo de la revisión de un modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    ChecksumMismatch(Companion),
    MissingCompanion(Companion),
    MissingMaterial(String),
    MissingTexture { material: String, texture: String },
}

/// Puerto: extrae los checksums de los compañeros presentes en un modelo.
///
/// Lo implementan los adaptadores de formato (cr-mdl); cr-app no conoce el
/// layout binario.
pub trait ModelChecksums: Send + Sync {
    fn checksums(&self, files: &ModelFiles) -> Result<Vec<(Companion, i32)>, DecodeError>;
}

/// Caso de uso: revisar los checksums de un modelo antes de decodificarlo.
pub struct CheckModel<'a> {
    pub checksums: &'a dyn ModelChecksums,
}

impl<'a> CheckModel<'a> {
    /// Devuelve todos los desajustes de checksum encontrados.
    ///
    /// El checksum del MDL es la referencia; cada compañero presente cuyo
    /// checksum difiera produce un `Finding::ChecksumMismatch`.
    pub fn execute(
        &self,
        source: &dyn ModelSource,
        mdl: &RelPath,
    ) -> Result<Vec<Finding>, DecompileError> {
        let files = load_model_files(source, mdl).map_err(DecompileError::Store)?;
        let checksums = self
            .checksums
            .checksums(&files)
            .map_err(DecompileError::Decode)?;

        let expected = checksums
            .iter()
            .find(|(companion, _)| *companion == Companion::Mdl)
            .map(|(_, value)| *value);

        let mut findings = Vec::new();
        if let Some(expected) = expected {
            for (companion, actual) in &checksums {
                if *companion != Companion::Mdl && *actual != expected {
                    findings.push(Finding::ChecksumMismatch(*companion));
                }
            }
        }

        Ok(findings)
    }
}
