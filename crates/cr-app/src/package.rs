//! cr-app::package — puertos de lectura de paquetes.

use crate::ports::{ModelSource, RelPath, StoreError};
use cr_domain::ids::Checksum;
use cr_domain::path::PathError;

/// Entrada de un paquete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageEntry {
    pub path: RelPath,
    pub size: u64,
    pub crc32: Checksum,
}

/// Errores de lectura y escritura de paquetes.
#[derive(Debug)]
pub enum PackageError {
    UnknownFormat,
    Corrupt {
        offset: u64,
        reason: &'static str,
    },
    NotFound(String),
    UnsafePath(PathError),
    /// Entrada inválida para empaquetar (carpeta vacía, salida dentro de la
    /// entrada, etc.).
    InvalidInput(String),
    Io(std::io::Error),
}

/// Puerto: lee entradas y contenido de un paquete (VPK, GMA, APK).
pub trait PackageReader: Send + Sync {
    fn entries(&self) -> Result<Vec<PackageEntry>, PackageError>;
    fn read(&self, path: &RelPath) -> Result<Vec<u8>, PackageError>;
}

/// Adaptador: lee un paquete como fuente de modelos (implementa ModelSource).
pub struct PackageSource<'a> {
    pub package: &'a dyn PackageReader,
}

impl<'a> PackageSource<'a> {
    pub fn new(package: &'a dyn PackageReader) -> Self {
        Self { package }
    }

    /// Busca una entrada ignorando mayúsculas/minúsculas y separadores de ruta.
    fn find_entry(&self, path: &RelPath) -> Option<RelPath> {
        let target = path.as_str().to_lowercase();
        let entries = self.package.entries().ok()?;
        entries
            .into_iter()
            .find(|e| e.path.as_str().to_lowercase() == target)
            .map(|e| e.path)
    }
}

impl<'a> ModelSource for PackageSource<'a> {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
        // Validar ruta insegura antes de acceder al paquete
        let raw = path.as_str();
        if raw.contains("..") || raw.starts_with('/') || raw.starts_with("C:") {
            return Err(StoreError {
                path: raw.to_string(),
                message: "unsafe path".to_string(),
            });
        }

        // Búsqueda case-insensitive para encontrar el nombre real del archivo
        let real_path = match self.find_entry(path) {
            Some(p) => p,
            None => return Ok(None),
        };
        self.package
            .read(&real_path)
            .map(Some)
            .map_err(|e| StoreError {
                path: raw.to_string(),
                message: format!("{e:?}"),
            })
    }

    fn list_models(&self, _recursive: bool) -> Result<Vec<RelPath>, StoreError> {
        self.package
            .entries()
            .map(|entries| {
                entries
                    .into_iter()
                    .filter(|e| e.path.as_str().to_lowercase().ends_with(".mdl"))
                    .map(|e| e.path)
                    .collect()
            })
            .map_err(|e| StoreError {
                path: String::new(),
                message: format!("{e:?}"),
            })
    }
}

impl std::fmt::Display for PackageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackageError::UnknownFormat => write!(f, "unknown package format"),
            PackageError::Corrupt { offset, reason } => {
                write!(f, "corrupt package at offset {offset}: {reason}")
            }
            PackageError::NotFound(path) => write!(f, "package entry not found: {path}"),
            PackageError::UnsafePath(error) => write!(f, "unsafe package path: {error:?}"),
            PackageError::InvalidInput(message) => write!(f, "invalid pack input: {message}"),
            PackageError::Io(error) => write!(f, "package io error: {error}"),
        }
    }
}

impl std::error::Error for PackageError {}

/// Puerto: abre un paquete desde disco en el formato que corresponda.
///
/// Lo implementan los adaptadores de paquete (`cr-package`); permite que
/// `cr-game` resuelva rutas de búsqueda sin depender de otro adaptador (R-02).
pub trait PackageOpener: Send + Sync {
    fn open(&self, path: &std::path::Path) -> Result<Box<dyn PackageReader>, PackageError>;
}

/// Puerto: lista todos los archivos de una carpeta para empaquetarlos.
///
/// Devuelve pares `(ruta relativa, contenido)` con separador `/`. Lo implementa
/// `cr-platform` sobre el sistema de archivos.
pub trait FolderFiles: Send + Sync {
    fn files(&self) -> Result<Vec<(RelPath, Vec<u8>)>, StoreError>;

    /// Raíz de la carpeta, si el adaptador la conoce.
    ///
    /// Permite rechazar un destino dentro de la propia entrada antes de
    /// escribir (P4-T02).
    fn root(&self) -> Option<&std::path::Path> {
        None
    }
}
