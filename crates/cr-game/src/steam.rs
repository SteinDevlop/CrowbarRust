//! cr-game::steam — detección de bibliotecas de Steam.

use crate::keyvalues::{Node, parse};
use std::path::{Path, PathBuf};

/// Lee las bibliotecas de Steam desde `steamapps/libraryfolders.vdf`.
pub fn libraries(steam_root: &Path) -> Result<Vec<PathBuf>, crate::keyvalues::KvError> {
    let vdf_path = steam_root.join("steamapps/libraryfolders.vdf");
    let content = std::fs::read_to_string(&vdf_path).map_err(|e| {
        crate::keyvalues::KvError::ParseError(format!("failed to read libraryfolders.vdf: {e}"))
    })?;

    let root = parse(&content)?;

    let mut libraries = Vec::new();
    if let Node::Table(entries) = root {
        // libraryfolders.vdf: root has one entry "libraryfolders" → Table,
        // whose entries are numeric keys ("0", "1", ...) each mapping to a
        // Table containing "path" → Value.
        for (_, value) in entries {
            if let Node::Table(sub_entries) = value {
                for (key, sub_value) in sub_entries {
                    if key.parse::<u32>().is_ok()
                        && let Node::Table(sub_sub_entries) = sub_value
                    {
                        for (sub_key, sub_value) in sub_sub_entries {
                            if sub_key == "path"
                                && let Node::Value(path_str) = sub_value
                            {
                                libraries.push(PathBuf::from(path_str));
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(libraries)
}
