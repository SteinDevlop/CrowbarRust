//! cr-cli::pack — empaquetar una carpeta en VPK o GMA (F-11).
//!
//! Lee todos los archivos de la carpeta de forma recursiva y los escribe en un
//! único paquete. El formato se elige con `--format vpk|gma`.

use std::path::Path;

use cr_app::package::FolderFiles;

/// Empaqueta `folder` en `output` con el formato indicado (`vpk` o `gma`).
pub fn run(folder: &str, format: &str, output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let source = cr_platform::folder::DiskFolder::new(folder);
    let files = source
        .files()
        .map_err(|e| format!("cannot read folder {folder}: {}", e.message))?;

    if files.is_empty() {
        return Err(format!("no files to pack in {folder}").into());
    }

    let entries: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), contents.as_slice()))
        .collect();

    let dest = Path::new(output);
    match format {
        "vpk" => cr_package::vpk::write_vpk(dest, &entries)
            .map_err(|e| format!("vpk write failed: {e:?}"))?,
        "gma" => {
            let name = folder_name(folder);
            cr_package::gma::write_gma(dest, &entries, &name, "", "")
                .map_err(|e| format!("gma write failed: {e:?}"))?;
        }
        other => return Err(format!("unsupported format: {other} (use vpk|gma)").into()),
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
