//! cr-game::search_paths — rutas de búsqueda resueltas desde `gameinfo.txt`.
//!
//! Implementa F-16: expande `|gameinfo_path|`, `|all_source_engine_paths|` y
//! comodines `*`, descarta carpetas inexistentes y consulta los VPK de cada
//! ruta. Los paquetes se abren con el puerto `PackageOpener` (R-02).

use std::path::{Path, PathBuf};

use cr_app::game_files::{FileLocation, GameFiles};
use cr_app::package::{PackageOpener, PackageReader};
use cr_app::ports::{RelPath, StoreError};

use crate::keyvalues::{self, KvError, Node};

/// Rutas de búsqueda de un juego, con sus paquetes ya abiertos.
pub struct SearchPaths {
    paths: Vec<PathBuf>,
    packages: Vec<OpenedPackage>,
}

struct OpenedPackage {
    dir: PathBuf,
    path: PathBuf,
    reader: Box<dyn PackageReader>,
}

impl SearchPaths {
    /// Resuelve las rutas de `gameinfo.txt` del juego `game_dir`.
    ///
    /// Sin `gameinfo.txt` usa la propia carpeta del juego. Los tokens se
    /// expanden y las rutas inexistentes se descartan.
    pub fn from_gameinfo(game_dir: &Path, packages: &dyn PackageOpener) -> Result<Self, KvError> {
        let mut specs = read_search_paths(game_dir)?;
        if specs.is_empty() {
            specs.push("|gameinfo_path|".to_string());
        }

        let mut paths: Vec<PathBuf> = Vec::new();
        for spec in &specs {
            for candidate in expand_spec(game_dir, spec) {
                if !candidate.is_dir() {
                    continue;
                }
                let duplicate = paths.iter().any(|existing| same_path(existing, &candidate));
                if !duplicate {
                    paths.push(candidate);
                }
            }
        }

        let mut opened = Vec::new();
        for dir in &paths {
            for package_path in package_files(dir) {
                if let Ok(reader) = packages.open(&package_path) {
                    opened.push(OpenedPackage {
                        dir: dir.clone(),
                        path: package_path,
                        reader,
                    });
                }
            }
        }

        Ok(Self {
            paths,
            packages: opened,
        })
    }

    /// Rutas de búsqueda resueltas, en orden de prioridad.
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }
}

impl GameFiles for SearchPaths {
    fn find_all(&self, path: &RelPath) -> Result<Vec<FileLocation>, StoreError> {
        let mut out = Vec::new();

        for (priority, dir) in self.paths.iter().enumerate() {
            if resolve_on_disk(dir, path.as_str()).is_some() {
                out.push(FileLocation {
                    search_path: dir.clone(),
                    in_package: None,
                    priority,
                });
            }
        }

        let offset = self.paths.len();
        for (index, package) in self.packages.iter().enumerate() {
            if package_entry(&*package.reader, path.as_str()).is_some() {
                out.push(FileLocation {
                    search_path: package.dir.clone(),
                    in_package: Some(package.path.clone()),
                    priority: offset + index,
                });
            }
        }

        Ok(out)
    }

    fn read(&self, location: &FileLocation, path: &RelPath) -> Result<Vec<u8>, StoreError> {
        let raw = path.as_str();

        if let Some(package_path) = &location.in_package {
            let package = self
                .packages
                .iter()
                .find(|package| same_path(&package.path, package_path))
                .ok_or_else(|| StoreError {
                    path: raw.to_string(),
                    message: "package not opened".to_string(),
                })?;
            let real = package_entry(&*package.reader, raw).ok_or_else(|| StoreError {
                path: raw.to_string(),
                message: "not found in package".to_string(),
            })?;
            return package.reader.read(&real).map_err(|e| StoreError {
                path: raw.to_string(),
                message: format!("{e:?}"),
            });
        }

        let full = resolve_on_disk(&location.search_path, raw).ok_or_else(|| StoreError {
            path: raw.to_string(),
            message: "not found".to_string(),
        })?;
        std::fs::read(&full).map_err(|e| StoreError {
            path: raw.to_string(),
            message: e.to_string(),
        })
    }
}

/// Lee la lista de `GameInfo.FileSystem.SearchPaths` en orden de archivo.
fn read_search_paths(game_dir: &Path) -> Result<Vec<String>, KvError> {
    let gameinfo = game_dir.join("gameinfo.txt");
    let Ok(text) = std::fs::read_to_string(&gameinfo) else {
        return Ok(Vec::new());
    };

    let root = keyvalues::parse(&text)?;
    let gameinfo = table_get(&root, "GameInfo");
    let Some(file_system) = table_get(gameinfo.unwrap_or(&root), "FileSystem") else {
        return Ok(Vec::new());
    };
    let Some(search_paths) = table_get(file_system, "SearchPaths") else {
        return Ok(Vec::new());
    };

    let Node::Table(entries) = search_paths else {
        return Ok(Vec::new());
    };
    Ok(entries
        .iter()
        .filter_map(|(_, value)| match value {
            Node::Value(text) => Some(text.clone()),
            Node::Table(_) => None,
        })
        .collect())
}

/// Busca una clave en una tabla KeyValues ignorando mayúsculas.
fn table_get<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    let Node::Table(entries) = node else {
        return None;
    };
    entries
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, value)| value)
}

/// Expande tokens y comodines de una ruta de búsqueda.
fn expand_spec(game_dir: &Path, spec: &str) -> Vec<PathBuf> {
    let game = normalize_path(game_dir);
    let engine_root = game_dir
        .parent()
        .map(normalize_path)
        .unwrap_or_else(|| game.clone());

    let expanded = spec
        .replace('\\', "/")
        .replace("|gameinfo_path|", &game)
        .replace("|all_source_engine_paths|", &engine_root);

    let (root, rest) = split_root(&expanded);
    let segments: Vec<&str> = rest
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();

    let mut current = vec![root];
    for segment in segments {
        let mut next = Vec::new();
        for base in &current {
            if segment == "*" {
                expand_wildcard(base, &mut next);
            } else {
                next.push(base.join(segment));
            }
        }
        current = next;
    }
    current
}

/// Separa la raíz absoluta (unidad de Windows o `/`) del resto de la ruta.
fn split_root(expanded: &str) -> (PathBuf, String) {
    let bytes = expanded.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        let root_len = if bytes.len() >= 3 && (bytes[2] == b'/' || bytes[2] == b'\\') {
            3
        } else {
            2
        };
        let root = expanded.get(..root_len).unwrap_or(expanded);
        let rest = expanded.get(root_len..).unwrap_or_default();
        return (PathBuf::from(root), rest.to_string());
    }
    if let Some(rest) = expanded.strip_prefix('/') {
        return (PathBuf::from("/"), rest.to_string());
    }
    (PathBuf::new(), expanded.to_string())
}

/// Añade las subcarpetas de `base` ordenadas por nombre.
fn expand_wildcard(base: &Path, out: &mut Vec<PathBuf>) {
    if base.as_os_str().is_empty() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(base) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    out.extend(dirs);
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn same_path(left: &Path, right: &Path) -> bool {
    normalize_path(left).eq_ignore_ascii_case(&normalize_path(right))
}

/// Resuelve una ruta relativa dentro de `dir` ignorando mayúsculas.
fn resolve_on_disk(dir: &Path, rel: &str) -> Option<PathBuf> {
    let mut current = dir.to_path_buf();
    for segment in rel.split('/').filter(|segment| !segment.is_empty()) {
        let entries = std::fs::read_dir(&current).ok()?;
        let mut found = None;
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(segment)
            {
                found = Some(entry.path());
                break;
            }
        }
        current = found?;
    }
    current.is_file().then_some(current)
}

/// Devuelve la ruta real de una entrada del paquete, ignorando mayúsculas.
fn package_entry(reader: &dyn PackageReader, rel: &str) -> Option<RelPath> {
    reader
        .entries()
        .ok()?
        .into_iter()
        .find(|entry| entry.path.as_str().eq_ignore_ascii_case(rel))
        .map(|entry| entry.path)
}

/// VPK de una carpeta, sin los fragmentos `_NNN.vpk` de los paquetes divididos.
fn package_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("vpk"))
        })
        .filter(|path| !is_split_data_file(path))
        .collect();
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    files
}

fn is_split_data_file(path: &Path) -> bool {
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    let Some((prefix, suffix)) = stem.rsplit_once('_') else {
        return false;
    };
    !prefix.is_empty() && suffix.len() == 3 && suffix.chars().all(|digit| digit.is_ascii_digit())
}
