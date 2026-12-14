//! cr-cli::find — busca todas las copias de un archivo dentro de un juego (F-16).
//!
//! Resuelve las rutas de `gameinfo.txt` (tokens y comodines) y consulta
//! carpetas y paquetes. Cada ubicación se imprime como ruta en disco, o como
//! `<paquete>:<ruta>` si vive dentro de un paquete.

use std::path::Path;

use cr_app::game_files::GameFiles;
use cr_app::ports::RelPath;
use cr_game::search_paths::SearchPaths;
use cr_package::opener::VpkOpener;

/// Devuelve todas las ubicaciones de `relative` dentro de `game_dir`.
pub fn run(game_dir: &str, relative: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let game = SearchPaths::from_gameinfo(Path::new(game_dir), &VpkOpener)?;
    let rel = RelPath::new(relative).map_err(|e| format!("invalid path: {e:?}"))?;
    let locations = game.find_all(&rel).map_err(|e| e.message)?;
    Ok(locations
        .into_iter()
        .map(|location| match location.in_package {
            Some(package) => format!("{}:{relative}", package.display()),
            None => location.search_path.join(relative).display().to_string(),
        })
        .collect())
}
