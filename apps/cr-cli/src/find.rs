//! cr-cli::find — busca todas las copias de un archivo dentro de un juego (F-16).

use std::path::PathBuf;

use cr_app::game_files::GameFiles;
use cr_app::ports::RelPath;
use cr_game::game_files::FolderGameFiles;

/// Devuelve todas las ubicaciones de `relative` dentro de `game_dir`.
pub fn run(game_dir: &str, relative: &str) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let game = FolderGameFiles::new(game_dir);
    let rel = RelPath::new(relative).map_err(|e| format!("invalid path: {e:?}"))?;
    let locations = game.find_all(&rel).map_err(|e| e.message)?;
    Ok(locations
        .into_iter()
        .map(|location| location.search_path.join(relative))
        .collect())
}
