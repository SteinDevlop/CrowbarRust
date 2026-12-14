//! cr-platform::atomic — escritura atómica de archivos.
//!
//! Escribe en un temporal junto al destino y solo lo publica si el cierre
//! tiene éxito, de modo que un fallo no deja el destino a medias.

use std::io::Write;
use std::path::{Path, PathBuf};

use cr_app::pack::AtomicOutput;
use cr_app::package::PackageError;

/// Salida atómica sobre el sistema de archivos.
#[derive(Debug, Default, Clone, Copy)]
pub struct DiskAtomicOutput;

impl AtomicOutput for DiskAtomicOutput {
    fn write_with(
        &self,
        path: &Path,
        write: &mut dyn FnMut(&mut dyn Write) -> Result<(), PackageError>,
    ) -> Result<(), PackageError> {
        let temporary = temp_path(path);

        let result = (|| {
            let mut file = std::fs::File::create(&temporary).map_err(PackageError::Io)?;
            write(&mut file)?;
            file.sync_all().map_err(PackageError::Io)?;
            drop(file);
            if path.exists() {
                std::fs::remove_file(path).map_err(PackageError::Io)?;
            }
            std::fs::rename(&temporary, path).map_err(PackageError::Io)
        })();

        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }

        result
    }
}

/// Nombre del temporal: mismo directorio que el destino, sufijo del proceso.
fn temp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}
