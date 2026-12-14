//! cr-cli::pack — empaquetar una carpeta en VPK o GMA (F-11).
//!
//! Lee todos los archivos de la carpeta de forma recursiva y los escribe en un
//! único paquete. El formato se elige con `--format vpk|gma`. La escritura es
//! atómica: un fallo no deja el destino a medias.

use std::path::Path;

use cr_app::pack::PackFolder;
use cr_package::gma::GmaWriter;
use cr_package::vpk::VpkWriter;
use cr_platform::atomic::DiskAtomicOutput;
use cr_platform::folder::DiskFolder;

/// Empaqueta `folder` en `output` con el formato indicado (`vpk` o `gma`).
pub fn run(folder: &str, format: &str, output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let source = DiskFolder::new(folder);
    let destination = Path::new(output);
    let sink = DiskAtomicOutput;

    match format {
        "vpk" => {
            let pack = PackFolder {
                writer: &VpkWriter::default(),
                output: &sink,
            };
            pack.execute(&source, destination)?;
        }
        "gma" => {
            let writer = GmaWriter {
                title: folder_name(folder),
                description: String::new(),
                author: String::new(),
            };
            let pack = PackFolder {
                writer: &writer,
                output: &sink,
            };
            pack.execute(&source, destination)?;
        }
        other => {
            return Err(format!("unsupported format: {other} (use vpk|gma)").into());
        }
    }

    Ok(())
}

/// Nombre visible del addon: el último componente de la carpeta.
fn folder_name(folder: &str) -> String {
    Path::new(folder)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "crowbarrust".to_string())
}
