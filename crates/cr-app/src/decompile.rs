//! cr-app::decompile — caso de uso: descompilar un modelo.

use crate::ModelFiles;
use crate::ports::{
    Companion, DecodeError, ExportError, ExportOptions, FileStore, MdlVersion, ModelExporter,
    ModelSource, RelPath, StoreError,
};
use crate::registry::DecoderRegistry;
use std::fmt;

/// Error del caso de uso de descompilación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecompileError {
    Store(StoreError),
    Decode(DecodeError),
    Export(ExportError),
    NotFound(RelPath),
}

impl fmt::Display for DecompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecompileError::Store(e) => write!(f, "store error: {e:?}"),
            DecompileError::Decode(e) => write!(f, "decode error: {e:?}"),
            DecompileError::Export(e) => write!(f, "export error: {e:?}"),
            DecompileError::NotFound(path) => write!(f, "model not found: {}", path.as_str()),
        }
    }
}

impl std::error::Error for DecompileError {}

/// Informe de descompilación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecompileReport {
    pub written: Vec<RelPath>,
    pub warnings: Vec<crate::ports::Warning>,
}

/// Caso de uso: leer MDL y archivos asociados, decodificar, exportar, escribir.
pub struct DecompileModel<'a> {
    pub registry: &'a DecoderRegistry,
    pub exporter: &'a dyn ModelExporter,
}

impl<'a> DecompileModel<'a> {
    pub fn execute(
        &self,
        source: &dyn ModelSource,
        mdl: &RelPath,
        output: &dyn FileStore,
        options: &ExportOptions,
    ) -> Result<DecompileReport, DecompileError> {
        let files = load_model_files(source, mdl).map_err(DecompileError::Store)?;
        let version = peek_version(&files.mdl).map_err(DecompileError::Decode)?;
        let decoder = self
            .registry
            .find(version)
            .ok_or(DecompileError::Decode(DecodeError::Unsupported(version)))?;
        let decoded = decoder.decode(&files).map_err(DecompileError::Decode)?;
        let exported = self
            .exporter
            .export(&decoded.model, options)
            .map_err(DecompileError::Export)?;
        let mut written = Vec::new();
        for file in &exported {
            output
                .write(&file.path, &file.contents)
                .map_err(DecompileError::Store)?;
            written.push(file.path.clone());
        }
        Ok(DecompileReport {
            written,
            warnings: decoded.warnings,
        })
    }
}

/// Lee el MDL y sus archivos asociados (vvd, vtx, phy, ani).
pub fn load_model_files(source: &dyn ModelSource, mdl: &RelPath) -> Result<ModelFiles, StoreError> {
    let mdl_bytes = source.read(mdl)?.ok_or_else(|| StoreError {
        path: mdl.as_str().to_string(),
        message: "model file not found".to_string(),
    })?;

    let mut files = ModelFiles {
        mdl: mdl_bytes,
        vvd: None,
        vtx: None,
        phy: None,
        ani: None,
    };

    let stem = mdl.file_stem();
    for companion in [Companion::Vvd, Companion::Phy, Companion::Ani] {
        let path = format!("{stem}.{}", companion_ext(companion));
        if let Some(bytes) = source.read(&RelPath::new(&path).map_err(|e| StoreError {
            path: path.clone(),
            message: format!("{e:?}"),
        })?)? {
            match companion {
                Companion::Vvd => files.vvd = Some(bytes),
                Companion::Phy => files.phy = Some(bytes),
                Companion::Ani => files.ani = Some(bytes),
                Companion::Mdl | Companion::Vtx => {}
            }
        }
    }

    // VTX se lee con prioridad: dx11, dx90, dx80, sw, vtx (primero que exista).
    for ext in ["dx11.vtx", "dx90.vtx", "dx80.vtx", "sw.vtx", "vtx"] {
        let path = format!("{stem}.{ext}");
        if let Some(bytes) = source.read(&RelPath::new(&path).map_err(|e| StoreError {
            path: path.clone(),
            message: format!("{e:?}"),
        })?)? {
            files.vtx = Some(bytes);
            break;
        }
    }

    Ok(files)
}

/// Extensión de archivo por compañero.
fn companion_ext(companion: Companion) -> &'static str {
    match companion {
        Companion::Mdl => "mdl",
        Companion::Vvd => "vvd",
        Companion::Vtx => "vtx",
        Companion::Phy => "phy",
        Companion::Ani => "ani",
    }
}

/// Extrae la versión MDL de los 4 primeros bytes tras el magic "IDST".
fn peek_version(mdl: &[u8]) -> Result<crate::ports::MdlVersion, DecodeError> {
    if mdl.len() < 8 || &mdl[0..4] != b"IDST" {
        return Err(DecodeError::NotMdl);
    }
    let version = u32::from_le_bytes(mdl[4..8].try_into().unwrap());
    Ok(MdlVersion(version))
}
