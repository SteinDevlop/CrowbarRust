//! cr-app::game_files — puerto de búsqueda y lectura de archivos del juego.
//!
//! F-15/F-16: la revisión de un modelo busca materiales y texturas dentro del
//! juego (carpetas y paquetes) sin conocer el sistema de archivos.

use crate::ports::{RelPath, StoreError};
use std::path::PathBuf;

/// Ubicación de un archivo dentro del juego.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLocation {
    /// Carpeta base del juego o biblioteca donde se encontró la ruta.
    pub search_path: PathBuf,
    /// Si el archivo vive dentro de un paquete, ruta del paquete.
    pub in_package: Option<PathBuf>,
    /// Orden de prioridad (menor = se consulta primero).
    pub priority: usize,
}

/// Puerto: resuelve una ruta relativa dentro del juego.
pub trait GameFiles: Send + Sync {
    /// Devuelve todas las ubicaciones donde existe `path`, en orden de prioridad.
    fn find_all(&self, path: &RelPath) -> Result<Vec<FileLocation>, StoreError>;

    /// Lee el contenido de `path` desde `location`.
    fn read(&self, location: &FileLocation, path: &RelPath) -> Result<Vec<u8>, StoreError>;
}
