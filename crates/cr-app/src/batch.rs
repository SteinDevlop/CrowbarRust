//! cr-app::batch — descompilar lotes de modelos.

use crate::decompile::{DecompileError, DecompileModel as SingleDecompile};
use crate::ports::{
    CancelToken, ExportOptions, FileStore, ModelExporter, ModelSource, ProgressEvent, ProgressSink,
    RelPath,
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

/// Caso de uso: descompilar lote de modelos.
pub struct DecompileBatch<'a> {
    pub single: SingleDecompile<'a>,
}

impl<'a> DecompileBatch<'a> {
    pub fn new(registry: &'a DecoderRegistry, exporter: &'a dyn ModelExporter) -> Self {
        Self {
            single: SingleDecompile { registry, exporter },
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
        let models = source
            .list_models(recursive)
            .map_err(DecompileError::Store)?;

        let mut succeeded = Vec::new();
        let mut failed = Vec::new();
        let mut skipped = Vec::new();
        let mut cancelled = false;

        for mdl in models {
            if cancel.is_cancelled() {
                cancelled = true;
                break;
            }

            if skip.take() {
                skipped.push(mdl.clone());
                continue;
            }

            progress.report(ProgressEvent::Started(mdl.clone()));

            match self.single.execute(source, &mdl, output, options) {
                Ok(_) => {
                    succeeded.push(mdl.clone());
                    progress.report(ProgressEvent::Finished(mdl));
                }
                Err(e) => {
                    let msg = e.to_string();
                    failed.push((mdl.clone(), msg));
                    progress.report(ProgressEvent::Failed(mdl, e.to_string()));
                }
            }
        }

        Ok(BatchReport {
            succeeded,
            failed,
            skipped,
            cancelled,
        })
    }
}
