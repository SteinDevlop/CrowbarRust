//! cr-app::batch — descompilar lotes de modelos.

use crate::decompile::DecompileError;
use crate::ports::{
    CancelToken, ExportOptions, FileStore, ModelExporter, ModelSource, ProgressSink, RelPath,
};
use crate::registry::DecoderRegistry;
use crate::unpack::SkipFlag;

/// Informe de lote de descompilación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchReport {
    pub succeeded: Vec<RelPath>,
    pub failed: Vec<(RelPath, String)>,
    pub skipped: Vec<RelPath>,
    pub cancelled: bool,
}

/// Caso de uso: descompilar un modelo individual.
pub struct DecompileModel<'a> {
    pub registry: &'a DecoderRegistry,
    pub exporter: &'a dyn ModelExporter,
}

impl<'a> DecompileModel<'a> {
    pub fn new(registry: &'a DecoderRegistry, exporter: &'a dyn ModelExporter) -> Self {
        Self { registry, exporter }
    }
}

/// Caso de uso: descompilar lote de modelos.
pub struct DecompileBatch<'a> {
    pub single: DecompileModel<'a>,
}

impl<'a> DecompileBatch<'a> {
    pub fn new(registry: &'a DecoderRegistry, exporter: &'a dyn ModelExporter) -> Self {
        Self {
            single: DecompileModel::new(registry, exporter),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn execute(
        &self,
        source: &dyn ModelSource,
        recursive: bool,
        output: &dyn FileStore,
        options: &ExportOptions,
        progress: &dyn ProgressSink,
        cancel: &CancelToken,
        skip: &mut SkipFlag,
    ) -> Result<BatchReport, DecompileError> {
        let _ = source;
        let _ = recursive;
        let _ = output;
        let _ = options;
        let _ = progress;
        let _ = cancel;
        let _ = skip;
        Ok(BatchReport {
            succeeded: Vec::new(),
            failed: Vec::new(),
            skipped: Vec::new(),
            cancelled: false,
        })
    }
}
