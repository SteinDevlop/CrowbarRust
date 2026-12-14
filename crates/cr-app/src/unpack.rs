//! cr-app::unpack — desempaquetar paquetes a disco.

use crate::package::{PackageError, PackageReader};
use crate::ports::{CancelToken, FileStore, ProgressEvent, ProgressSink, RelPath};

/// Informe de desempaquetado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnpackReport {
    pub written: usize,
    pub failed: Vec<(RelPath, String)>,
}

/// Caso de uso: desempaquetar un paquete a disco.
pub struct UnpackPackage;

impl UnpackPackage {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        package: &dyn PackageReader,
        filter: Option<&str>,
        output: &dyn FileStore,
        progress: &dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<UnpackReport, PackageError> {
        let entries = package.entries()?;
        let mut written = 0;
        let mut failed: Vec<(RelPath, String)> = Vec::new();

        for entry in entries {
            if cancel.is_cancelled() {
                break;
            }

            let path_str = entry.path.as_str();

            // Filtro por nombre de archivo (coincidencia parcial)
            if let Some(f) = filter
                && !path_str.contains(f)
            {
                continue;
            }

            // Ruta insegura: rechazar y continuar
            if path_str.contains("..") || path_str.starts_with('/') || path_str.starts_with("C:") {
                failed.push((entry.path.clone(), "unsafe path".to_string()));
                progress.report(ProgressEvent::Failed(
                    entry.path.clone(),
                    "unsafe path".to_string(),
                ));
                continue;
            }

            match package.read(&entry.path) {
                Ok(contents) => {
                    if let Err(e) = output.write(&entry.path, &contents) {
                        failed.push((entry.path.clone(), format!("{e:?}")));
                        progress
                            .report(ProgressEvent::Failed(entry.path.clone(), format!("{e:?}")));
                    } else {
                        written += 1;
                        progress.report(ProgressEvent::Finished(entry.path.clone()));
                    }
                }
                Err(e) => {
                    failed.push((entry.path.clone(), format!("{e:?}")));
                    progress.report(ProgressEvent::Failed(entry.path.clone(), format!("{e:?}")));
                }
            }
        }

        Ok(UnpackReport { written, failed })
    }
}

/// Señal de omisión para lotes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkipFlag {
    skip: bool,
}

impl SkipFlag {
    pub fn request(&mut self) {
        self.skip = true;
    }

    pub fn take(&mut self) -> bool {
        let was = self.skip;
        self.skip = false;
        was
    }

    pub fn is_cancelled(&self) -> bool {
        self.skip
    }
}

impl Default for UnpackPackage {
    fn default() -> Self {
        Self::new()
    }
}
