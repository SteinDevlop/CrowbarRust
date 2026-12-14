//! cr-cli::inspect — resumen de un modelo MDL (F-18).
//!
//! Muestra nombre, versión, checksum, huesos, materiales, body parts,
//! secuencias y triángulos por LOD. Con `--json` emite el resumen como JSON.

use std::path::Path;

use cr_app::inspect::{InspectModel, ModelSummary};
use cr_app::ports::RelPath;
use cr_platform::folder::FolderSource;

/// Inspecciona `path` e imprime el resumen (JSON si `json` es verdadero).
pub fn run(path: &str, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let summary = summarize(path)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
        return Ok(());
    }

    println!("MDL: {}", summary.name);
    println!("version: {}", summary.version);
    println!("checksum: {}", summary.checksum);
    println!("bones: {}", summary.bones);
    println!("materials: {}", summary.materials);
    println!("body_parts: {}", summary.body_parts);
    println!("sequences: {}", summary.sequences);
    println!(
        "triangles_per_lod: {}",
        summary
            .triangles_per_lod
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

fn summarize(path: &str) -> Result<ModelSummary, Box<dyn std::error::Error>> {
    let model_path = Path::new(path);
    let parent = model_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = model_path
        .file_name()
        .ok_or("invalid model path")?
        .to_string_lossy()
        .into_owned();

    let source = FolderSource::new(parent);
    let rel = RelPath::new(&file_name).map_err(|e| format!("invalid model path: {e:?}"))?;
    let inspector = cr_mdl::inspect::InspectMdl;
    let use_case = InspectModel {
        inspector: &inspector,
    };
    Ok(use_case.execute(&source, &rel)?)
}
