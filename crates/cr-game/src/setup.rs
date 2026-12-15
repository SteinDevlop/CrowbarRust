//! cr-game::setup — detección de juegos instalados en una biblioteca de Steam.
//!
//! Busca carpetas que contengan `gameinfo.txt` (ancla del juego) y, en esa
//! misma carpeta o en la carpeta padre, un `bin/studiomdl` (nativo o mediante
//! Proton) y opcionalmente un `bin/hlmv` (visor de modelos).

use cr_app::tools::{Engine, GameSetup};
use std::path::{Path, PathBuf};

/// Nombres del compilador de modelos (con y sin extensión de Windows).
const STUDIOMDL_NAMES: &[&str] = &["studiomdl.exe", "studiomdl"];

/// Nombres del visor de modelos (con y sin extensión de Windows).
const MODEL_VIEWER_NAMES: &[&str] = &["hlmv.exe", "hlmv"];

/// Busca un ejecutable conocido dentro de `bin/` bajo `base`.
fn find_tool(base: &Path, names: &[&str]) -> Option<PathBuf> {
    let bin_dir = base.join("bin");
    if !bin_dir.is_dir() {
        return None;
    }
    for name in names {
        let candidate = bin_dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Devuelve la carpeta `common` de Steam a partir de una ruta dada por el
/// usuario. Acepta la raíz de Steam (`...\Steam`), `...\Steam\steamapps` o
/// directamente `...\Steam\steamapps\common`.
fn steam_common_dir(library: &Path) -> Option<PathBuf> {
    let candidates = [
        library.join("steamapps").join("common"),
        library.join("common"),
        library.to_path_buf(),
    ];
    for c in candidates {
        if c.is_dir() {
            return Some(c);
        }
    }
    None
}

/// Detecta juegos instalados en una biblioteca de Steam.
///
/// Para cada carpeta bajo `common` que contenga `gameinfo.txt`, se considera
/// un juego. Las herramientas (`studiomdl`, `hlmv`) se buscan en `bin/` de la
/// propia carpeta del juego y, si no están, en `bin/` de la carpeta padre
/// (caso típico de Steam: `...\common\Left 4 Dead 2\left4dead2\` con las
/// herramientas en `...\common\Left 4 Dead 2\bin\`).
pub fn detect(library: &Path) -> Result<Vec<GameSetup>, crate::keyvalues::KvError> {
    let mut games = Vec::new();

    let common = match steam_common_dir(library) {
        Some(c) => c,
        None => return Ok(games),
    };

    if let Ok(entries) = std::fs::read_dir(&common) {
        for entry in entries.flatten() {
            let game_root = entry.path();
            if !game_root.is_dir() {
                continue;
            }

            // Candidatos: la carpeta directamente bajo `common` y sus
            // subcarpetas (por si el juego está anidado un nivel).
            let mut candidate_dirs: Vec<PathBuf> = vec![game_root.clone()];
            if let Ok(inner) = std::fs::read_dir(&game_root) {
                for e in inner.flatten() {
                    if e.path().is_dir() {
                        candidate_dirs.push(e.path());
                    }
                }
            }

            for game_dir in candidate_dirs {
                let gameinfo = game_dir.join("gameinfo.txt");
                if !gameinfo.is_file() {
                    continue;
                }

                // Buscar studiomdl en bin/ del juego o en bin/ del padre.
                let studiomdl = find_tool(&game_dir, STUDIOMDL_NAMES)
                    .or_else(|| {
                        game_dir
                            .parent()
                            .and_then(|p| find_tool(p, STUDIOMDL_NAMES))
                    });

                let studiomdl = match studiomdl {
                    Some(p) => p,
                    None => continue,
                };

                let model_viewer = find_tool(&game_dir, MODEL_VIEWER_NAMES)
                    .or_else(|| {
                        game_dir
                            .parent()
                            .and_then(|p| find_tool(p, MODEL_VIEWER_NAMES))
                    });

                let name = game_dir
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();

                games.push(GameSetup {
                    name,
                    engine: Engine::Source,
                    game_dir,
                    studiomdl,
                    model_viewer,
                    mapping_tool: None,
                    executable: None,
                    app_id: None,
                });
            }
        }
    }

    Ok(games)
}
