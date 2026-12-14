//! cr-cli::check — revisión de un modelo dentro de un juego (F-15).
//!
//! Comprueba checksums de los compañeros y la existencia de materiales y
//! texturas referenciados por el modelo.

use cr_app::check::{CheckModel, Finding};
use cr_app::ports::RelPath;
use cr_game::search_paths::SearchPaths;
use cr_mdl::checksums::MdlChecksums;
use cr_mdl::materials::MdlMaterials;
use cr_package::opener::VpkOpener;
use cr_platform::folder::FolderSource;
use cr_texture::vmt::StandardVmt;

/// Ejecuta la revisión de `model_rel` (relativo a `game_dir`).
pub fn run(game_dir: &str, model_rel: &str) -> Result<Vec<Finding>, Box<dyn std::error::Error>> {
    let source = FolderSource::new(game_dir);
    let game = SearchPaths::from_gameinfo(std::path::Path::new(game_dir), &VpkOpener)?;
    let checksums = MdlChecksums;
    let materials = MdlMaterials;
    let vmt = StandardVmt;

    let check = CheckModel {
        checksums: &checksums,
        materials: Some(&materials),
        vmt: Some(&vmt),
        game: Some(&game),
    };

    let mdl = RelPath::new(model_rel).map_err(|e| format!("invalid model path: {e:?}"))?;
    let findings = check.execute(&source, &mdl).map_err(|e| e.to_string())?;
    Ok(findings)
}
