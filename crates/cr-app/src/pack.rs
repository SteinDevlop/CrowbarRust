//! cr-app::pack — caso de uso: empaquetar una carpeta en un paquete.
//!
//! F-11: `PackFolder` combina un escritor de paquete con una salida atómica,
//! rechaza carpetas vacías y destinos dentro de la carpeta de entrada.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::package::{FolderFiles, PackageError};
use crate::ports::RelPath;

/// Puerto: escribe un paquete a partir de sus entradas.
///
/// Lo implementan los adaptadores de formato (`cr-package`).
pub trait PackageWriter: Send + Sync {
    fn pack(&self, files: &[(RelPath, Vec<u8>)], out: &mut dyn Write) -> Result<(), PackageError>;
}

/// Puerto: escribe un destino de forma atómica.
///
/// La escritura ocurre en un temporal y solo se publica si el cierre tiene
/// éxito; un fallo no deja el destino a medias (P4-T02).
pub trait AtomicOutput {
    fn write_with(
        &self,
        path: &Path,
        write: &mut dyn FnMut(&mut dyn Write) -> Result<(), PackageError>,
    ) -> Result<(), PackageError>;
}

/// Caso de uso: empaquetar una carpeta en `dest`.
pub struct PackFolder<'a> {
    pub writer: &'a dyn PackageWriter,
    pub output: &'a dyn AtomicOutput,
}

impl<'a> PackFolder<'a> {
    /// Empaqueta los archivos de `input` en `dest`.
    ///
    /// Falla antes de escribir si la carpeta está vacía o si `dest` cae dentro
    /// de la carpeta de entrada.
    pub fn execute(&self, input: &dyn FolderFiles, dest: &Path) -> Result<(), PackageError> {
        let files = input
            .files()
            .map_err(|e| PackageError::InvalidInput(e.message))?;

        if files.is_empty() {
            return Err(PackageError::InvalidInput(
                "no files to pack in input folder".to_string(),
            ));
        }

        if let Some(root) = input.root()
            && is_inside(dest, root)
        {
            return Err(PackageError::InvalidInput(
                "output path is inside the input folder".to_string(),
            ));
        }

        let mut write = |out: &mut dyn Write| self.writer.pack(&files, out);
        self.output.write_with(dest, &mut write)
    }
}

/// Indica si `dest` está dentro de `root` (comparación sin distinguir
/// mayúsculas, separadores normalizados).
fn is_inside(dest: &Path, root: &Path) -> bool {
    let root = absolute(root);
    let dest = absolute(dest);
    let root_text = normalize(&root);
    let dest_text = normalize(&dest);
    dest_text == root_text || dest_text.starts_with(&format!("{root_text}/"))
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

fn normalize(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase()
}
