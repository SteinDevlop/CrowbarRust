//! cr-cli::decompile — comando de descompilación.
//!
//! Conecta el caso de uso `DecompileBatch` (cr-app) con fuentes y almacenes
//! concretos (cr-platform, cr-package). En Phase 2 no hay decodificadores ni
//! exportadores reales registrados, por lo que el lote ejecuta, lista modelos
//! y reporta cada uno como fallido (versión no soportada) sin abortar.

use cr_app::SkipFlag;
use cr_app::batch::DecompileBatch;
use cr_app::package::PackageSource;
use cr_app::ports::{CancelToken, ExportOptions, ModelExporter, ProgressSink};
use cr_app::registry::DecoderRegistry;
use cr_package::{gma, vpk};
use cr_platform::folder::FolderSource;
use std::path::Path;

/// Exportador nulo: no produce archivos de salida (Phase 2 sin exportador real).
struct NullExporter;

impl ModelExporter for NullExporter {
    fn export(
        &self,
        _model: &cr_app::domain::Model,
        _options: &ExportOptions,
    ) -> Result<Vec<cr_app::ports::ExportedFile>, cr_app::ports::ExportError> {
        Ok(vec![])
    }
}

/// Sumidero de progreso nulo.
struct NullSink;

impl ProgressSink for NullSink {
    fn report(&self, _event: cr_app::ports::ProgressEvent) {}
}

/// Error al abrir un paquete (VPK/GMA). Envuelve `cr_app::PackageError`
/// para que se pueda convertir a `Box<dyn std::error::Error>`.
#[derive(Debug)]
struct PackageOpenError(String);

impl std::fmt::Display for PackageOpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for PackageOpenError {}

/// Abre un paquete VPK o GMA según el formato detectado por los bytes mágicos.
fn open_package(
    path: &Path,
) -> Result<Box<dyn cr_app::package::PackageReader>, Box<dyn std::error::Error>> {
    let data = std::fs::read(path)?;
    if data.len() >= 4 && &data[0..4] == b"GMAD" {
        Ok(gma::open(path)
            .map_err(|e| Box::<dyn std::error::Error>::from(PackageOpenError(format!("{e:?}"))))?)
    } else {
        Ok(vpk::open(path)
            .map_err(|e| Box::<dyn std::error::Error>::from(PackageOpenError(format!("{e:?}"))))?)
    }
}

pub fn run_folder(
    folder: &str,
    output_dir: &str,
    recursive: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let source = FolderSource::new(folder);
    let output = FolderSource::new(output_dir);
    let registry = DecoderRegistry::new(vec![]);
    let exporter = &NullExporter;
    let sink = &NullSink;
    let cancel = &CancelToken::default();
    let mut skip = SkipFlag::default();

    let batch = DecompileBatch::new(&registry, exporter);
    let report = batch.execute(
        &source,
        recursive,
        &output,
        &ExportOptions::default(),
        sink,
        cancel,
        &mut skip,
    )?;

    if !report.failed.is_empty() {
        eprintln!(
            "decompile folder: {} model(es) encontrado(s), {} falló(no soportado aún)",
            report.succeeded.len() + report.failed.len(),
            report.failed.len()
        );
    }

    Ok(())
}

pub fn run_package(
    package_path: &str,
    output_dir: &str,
    _model: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(package_path);
    let reader = open_package(path)?;
    let source = PackageSource::new(&*reader);
    let output = FolderSource::new(output_dir);
    let registry = DecoderRegistry::new(vec![]);
    let exporter = &NullExporter;
    let sink = &NullSink;
    let cancel = &CancelToken::default();
    let mut skip = SkipFlag::default();

    let batch = DecompileBatch::new(&registry, exporter);
    let report = batch.execute(
        &source,
        true,
        &output,
        &ExportOptions::default(),
        sink,
        cancel,
        &mut skip,
    )?;

    if !report.failed.is_empty() {
        eprintln!(
            "decompile package: {} model(es) encontrado(s), {} falló(no soportado aún)",
            report.succeeded.len() + report.failed.len(),
            report.failed.len()
        );
    }

    Ok(())
}
