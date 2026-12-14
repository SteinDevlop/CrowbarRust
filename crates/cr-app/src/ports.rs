//! cr-app::ports — puertos definidos por los consumidores (cr-app).
//!
//! Los adaptadores (cr-mdl, cr-export, cr-platform, apps/) implementan estos
//! traits. cr-app no conoce formatos, rutas del SO ni la interfaz.

use crate::domain::Model;
use cr_domain::path::{PathError, RelPath as DomainRelPath};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub use cr_domain::ids::MdlVersion;

/// Compañeros de un MDL que pueden leerse junto con él.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Companion {
    Mdl,
    Vvd,
    Vtx,
    Phy,
    Ani,
}

/// Archivos crudos leídos de la fuente.
#[derive(Debug, Clone)]
pub struct ModelFiles {
    pub mdl: Vec<u8>,
    pub vvd: Option<Vec<u8>>,
    pub vtx: Option<Vec<u8>>,
    pub phy: Option<Vec<u8>>,
    pub ani: Option<Vec<u8>>,
}

/// Errores de decodificación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    NotMdl,
    Unsupported(MdlVersion),
    Missing(Companion),
    Corrupt {
        file: Companion,
        offset: u64,
        reason: &'static str,
    },
    ChecksumMismatch(Companion),
}

/// Resultado decodificado.
#[derive(Debug, Clone)]
pub struct Decoded {
    pub model: Model,
    pub warnings: Vec<Warning>,
}

/// Avisos no fatales del decodificador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    PhyChecksumMismatch,
    MissingPhy,
    Unsupported(&'static str),
}

/// Puerto: lee un modelo y sus archivos asociados.
pub trait ModelSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError>;
    fn list_models(&self, recursive: bool) -> Result<Vec<RelPath>, StoreError>;
}

/// Error de almacén de archivos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError {
    pub path: String,
    pub message: String,
}

/// Puerto: escribe archivos generados.
pub trait FileStore {
    fn write(&self, path: &RelPath, contents: &[u8]) -> Result<(), StoreError>;
}

/// Puerto: decodifica binarios → Modelo.
pub trait ModelDecoder: Send + Sync {
    fn versions(&self) -> &[MdlVersion];
    fn decode(&self, files: &ModelFiles) -> Result<Decoded, DecodeError>;
    fn supports(&self, version: MdlVersion) -> bool {
        self.versions().contains(&version)
    }
}

/// Opciones de exportación.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportOptions {
    pub qc: bool,
    pub reference_meshes: bool,
    pub lod_meshes: bool,
    pub physics: bool,
    pub animations: bool,
    pub vertex_animations: bool,
    pub procedural_bones: bool,
}

/// Archivo generado por el exportador.
#[derive(Debug, Clone)]
pub struct ExportedFile {
    pub path: RelPath,
    pub contents: Vec<u8>,
}

/// Error de exportación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    Inconsistent(&'static str),
    Path(PathError),
}

/// Puerto: serializa Modelo → archivos de texto (QC, SMD, VTA, VRD, DMX).
pub trait ModelExporter: Send + Sync {
    fn export(
        &self,
        model: &Model,
        options: &ExportOptions,
    ) -> Result<Vec<ExportedFile>, ExportError>;
}

/// Ruta interna de paquete (separador `/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelPath(String);

impl RelPath {
    pub fn new(raw: &str) -> Result<Self, PathError> {
        DomainRelPath::new(raw).map(|r| Self(r.as_str().to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn file_stem(&self) -> &str {
        let name = self.0.rsplit_once('/').map(|(_, f)| f).unwrap_or(&self.0);
        name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name)
    }
}

/// Evento de progreso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressEvent {
    Started(RelPath),
    Warning(Warning),
    Finished(RelPath),
    Failed(RelPath, String),
    Line(String),
}

/// Puerto: recibe eventos de progreso.
pub trait ProgressSink: Send + Sync {
    fn report(&self, event: ProgressEvent);
}

/// Token de cancelación compartido entre hilos.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    /// Crea un `CancelToken` con estado de cancelación compartido.
    ///
    /// Útil para compartir el mismo token entre hilos o componentes.
    pub fn shared(cancelled: Arc<AtomicBool>) -> Self {
        Self { cancelled }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}
