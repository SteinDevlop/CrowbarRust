//! cr-game::game_files — implementación de `GameFiles` sobre una carpeta de juego.
//!
//! F-15: la revisión de modelos busca materiales y texturas relativos a la
//! raíz del juego (por ejemplo `materials/models/...`).

use cr_app::game_files::{FileLocation, GameFiles};
use cr_app::ports::{RelPath, StoreError};
use std::path::PathBuf;

/// Acceso a los archivos de un juego almacenado en disco.
pub struct FolderGameFiles {
    root: PathBuf,
}

impl FolderGameFiles {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl GameFiles for FolderGameFiles {
    fn find_all(&self, path: &RelPath) -> Result<Vec<FileLocation>, StoreError> {
        let full = self.root.join(path.as_str());
        if full.is_file() {
            Ok(vec![FileLocation {
                search_path: self.root.clone(),
                in_package: None,
                priority: 0,
            }])
        } else {
            Ok(Vec::new())
        }
    }

    fn read(&self, location: &FileLocation, path: &RelPath) -> Result<Vec<u8>, StoreError> {
        let full = location.search_path.join(path.as_str());
        std::fs::read(&full).map_err(|e| StoreError {
            path: path.as_str().to_string(),
            message: e.to_string(),
        })
    }
}
