//! cr-platform::folder — ModelSource y FileStore sobre carpetas de disco.
//!
//! Todas las rutas se resuelven contra `base_dir` usando el separador `/`
//! de `RelPath`. No se puede salir de `base_dir` porque `RelPath` rechaza
//! rutas absolutas y traversal `..`.

use cr_app::package::FolderFiles;
use cr_app::ports::{FileStore, ModelSource, RelPath, StoreError};
use std::path::{Path, PathBuf};

/// Fuente y almacén de archivos basado en una carpeta de disco.
///
/// Implementa tanto `ModelSource` (leer y listar) como `FileStore` (escribir).
pub struct FolderSource {
    base_dir: PathBuf,
}

impl FolderSource {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    fn full_path(&self, path: &RelPath) -> PathBuf {
        self.base_dir.join(path.as_str())
    }
}

impl ModelSource for FolderSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
        let full = self.full_path(path);
        match std::fs::read(&full) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(StoreError {
                path: path.as_str().to_string(),
                message: e.to_string(),
            }),
        }
    }

    fn list_models(&self, recursive: bool) -> Result<Vec<RelPath>, StoreError> {
        if !self.base_dir.exists() {
            return Ok(Vec::new());
        }
        let mut models = Vec::new();
        list_models_recursive(&self.base_dir, &self.base_dir, recursive, &mut models)?;
        Ok(models)
    }
}

impl FileStore for FolderSource {
    fn write(&self, path: &RelPath, contents: &[u8]) -> Result<(), StoreError> {
        let full = self.full_path(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(|e| StoreError {
                path: path.as_str().to_string(),
                message: e.to_string(),
            })?;
        }
        std::fs::write(&full, contents).map_err(|e| StoreError {
            path: path.as_str().to_string(),
            message: e.to_string(),
        })?;
        Ok(())
    }
}

/// Lector de todos los archivos de una carpeta para empaquetarlos.
pub struct DiskFolder {
    base_dir: PathBuf,
}

impl DiskFolder {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }
}

impl FolderFiles for DiskFolder {
    fn files(&self) -> Result<Vec<(RelPath, Vec<u8>)>, StoreError> {
        let mut out = Vec::new();
        if !self.base_dir.exists() {
            return Ok(out);
        }
        collect_all_files(&self.base_dir, &self.base_dir, &mut out)?;
        out.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        Ok(out)
    }

    fn root(&self) -> Option<&Path> {
        Some(&self.base_dir)
    }
}

fn collect_all_files(
    base_dir: &Path,
    current_dir: &Path,
    out: &mut Vec<(RelPath, Vec<u8>)>,
) -> Result<(), StoreError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(current_dir)
        .map_err(|e| StoreError {
            path: current_dir.to_string_lossy().to_string(),
            message: e.to_string(),
        })?
        .map(|entry| {
            entry.map(|e| e.path()).map_err(|e| StoreError {
                path: current_dir.to_string_lossy().to_string(),
                message: e.to_string(),
            })
        })
        .collect::<Result<_, _>>()?;
    entries.sort();

    for path in entries {
        if path.is_dir() {
            collect_all_files(base_dir, &path, out)?;
        } else if path.is_file() {
            let rel = path.strip_prefix(base_dir).map_err(|e| StoreError {
                path: path.to_string_lossy().to_string(),
                message: e.to_string(),
            })?;
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            let rel_path = RelPath::new(&rel_str).map_err(|e| StoreError {
                path: rel_str.clone(),
                message: format!("invalid relative path: {e:?}"),
            })?;
            let contents = std::fs::read(&path).map_err(|e| StoreError {
                path: rel_str,
                message: e.to_string(),
            })?;
            out.push((rel_path, contents));
        }
    }
    Ok(())
}

fn list_models_recursive(
    base_dir: &Path,
    current_dir: &Path,
    recursive: bool,
    models: &mut Vec<RelPath>,
) -> Result<(), StoreError> {
    for entry in std::fs::read_dir(current_dir).map_err(|e| StoreError {
        path: base_dir.to_string_lossy().to_string(),
        message: e.to_string(),
    })? {
        let entry = entry.map_err(|e| StoreError {
            path: base_dir.to_string_lossy().to_string(),
            message: e.to_string(),
        })?;
        let path = entry.path();

        if path.is_dir() {
            if recursive {
                list_models_recursive(base_dir, &path, recursive, models)?;
            }
        } else if path.is_file()
            && let Some(ext) = path.extension()
            && ext == "mdl"
        {
            let rel = path.strip_prefix(base_dir).map_err(|e| StoreError {
                path: base_dir.to_string_lossy().to_string(),
                message: e.to_string(),
            })?;
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            models.push(RelPath::new(&rel_str).map_err(|e| StoreError {
                path: base_dir.to_string_lossy().to_string(),
                message: format!("invalid relative path: {e:?}"),
            })?);
        }
    }
    Ok(())
}
