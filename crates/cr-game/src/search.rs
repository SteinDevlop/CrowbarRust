//! cr-game::search — búsqueda de archivos en bibliotecas de Steam.
//!
//! Implementa F-16: orden de rutas de búsqueda y todas las copias de un
//! archivo. Dado un conjunto de bibliotecas (cada una con sus juegos
//! detectados), busca un archivo relativo en todos los directorios de
//! juego en orden, devolviendo cada copia encontrada.

use cr_app::tools::GameSetup;
use std::path::PathBuf;

/// Una biblioteca de Steam con los juegos detectados en ella.
#[derive(Debug, Clone)]
pub struct Library {
    pub path: PathBuf,
    pub games: Vec<GameSetup>,
}

/// Una copia de un archivo encontrada en una biblioteca.
#[derive(Debug, Clone)]
pub struct FoundCopy {
    pub library_path: PathBuf,
    pub game_name: String,
    pub file_path: PathBuf,
}

/// Busca `relative_path` en todas las bibliotecas en orden.
///
/// Para cada biblioteca, recorre sus juegos detectados y verifica si
/// existe `<game_dir>/<relative_path>`. Devuelve todas las copias
/// encontradas, en orden de biblioteca y luego de juego.
pub fn search_file(
    libraries: &[Library],
    relative_path: &str,
) -> Result<Vec<FoundCopy>, crate::keyvalues::KvError> {
    let mut results = Vec::new();

    for library in libraries {
        for game in &library.games {
            let file_path = game.game_dir.join(relative_path);
            if file_path.is_file() {
                results.push(FoundCopy {
                    library_path: library.path.clone(),
                    game_name: game.name.clone(),
                    file_path,
                });
            }
        }
    }

    Ok(results)
}
