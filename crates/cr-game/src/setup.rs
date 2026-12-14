//! cr-game::setup — detección de juegos instalados en una biblioteca de Steam.

use cr_app::tools::{Engine, GameSetup};
use std::path::Path;

/// Detecta juegos instalados en una biblioteca de Steam.
///
/// Busca carpetas que contengan `bin/studiomdl` y `gameinfo.txt`.
pub fn detect(library: &Path) -> Result<Vec<GameSetup>, crate::keyvalues::KvError> {
    let mut games = Vec::new();

    if let Ok(entries) = std::fs::read_dir(library) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let studiomdl = path.join("bin/studiomdl.exe");
            let gameinfo = path.join("gameinfo.txt");

            if studiomdl.exists() && gameinfo.exists() {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                games.push(GameSetup {
                    name,
                    engine: Engine::Source,
                    game_dir: path,
                    studiomdl,
                    model_viewer: None,
                    mapping_tool: None,
                    executable: None,
                    app_id: None,
                });
            }
        }
    }

    Ok(games)
}
