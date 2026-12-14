//! cr-package::gma — lector y escritor de paquetes GMA (Garry's Mod Addon).

use cr_app::pack::PackageWriter;
use cr_app::package::{PackageEntry, PackageError, PackageReader};
use cr_app::ports::RelPath;
use cr_domain::ids::Checksum;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

pub fn open(path: &Path) -> Result<Box<dyn PackageReader>, PackageError> {
    let data = fs::read(path).map_err(PackageError::Io)?;
    if data.len() < 4 || &data[0..4] != b"GMAD" {
        return Err(PackageError::UnknownFormat);
    }

    let _version = u8::from_le_bytes(data[4..5].try_into().unwrap());
    let _steamid = u64::from_le_bytes(data[5..13].try_into().unwrap());
    let _timestamp = u64::from_le_bytes(data[13..21].try_into().unwrap());

    let mut pos = 21;

    // Lista de cadenas requeridas (cada una terminada en 0, hasta cadena vacía)
    loop {
        if pos >= data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "unterminated required string",
            });
        }
        if data[pos] == 0 {
            pos += 1;
            break;
        }
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        pos += 1; // saltar el null terminator
    }

    // name, description, author (cada una terminada en 0)
    for _ in 0..3 {
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        if pos >= data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "unterminated header string",
            });
        }
        pos += 1; // saltar el null terminator
    }

    // addonVersion i32
    if pos + 4 > data.len() {
        return Err(PackageError::Corrupt {
            offset: pos as u64,
            reason: "addon version exceeds file",
        });
    }
    let _addon_version = i32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
    pos += 4;

    // Leer entradas
    let mut entries_info: Vec<(String, i64, u32)> = Vec::new(); // (name, size, crc)
    loop {
        if pos + 4 > data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "entry number exceeds file",
            });
        }
        let entry_number = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
        pos += 4;

        if entry_number == 0 {
            break; // fin de entradas
        }

        // Leer ruta (terminada en 0)
        let path_start = pos;
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        if pos >= data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "unterminated entry path",
            });
        }
        let entry_path = String::from_utf8(data[path_start..pos].to_vec()).map_err(|_| {
            PackageError::Corrupt {
                offset: path_start as u64,
                reason: "invalid UTF-8 in entry path",
            }
        })?;
        pos += 1; // saltar null terminator

        // size i64
        if pos + 8 > data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "entry size exceeds file",
            });
        }
        let size = i64::from_le_bytes(data[pos..pos + 8].try_into().unwrap());
        pos += 8;

        if size < 0 {
            return Err(PackageError::Corrupt {
                offset: pos as u64 - 8,
                reason: "negative entry size",
            });
        }

        // crc u32
        if pos + 4 > data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "entry crc exceeds file",
            });
        }
        let crc = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
        pos += 4;

        entries_info.push((entry_path, size, crc));
    }

    // Leer contenidos concatenados
    let mut entries_map: HashMap<String, Vec<u8>> = HashMap::new();
    for (name, size, _crc) in &entries_info {
        let size_usize = *size as usize;
        if pos + size_usize > data.len() {
            return Err(PackageError::Corrupt {
                offset: pos as u64,
                reason: "entry data exceeds file",
            });
        }
        let contents = data[pos..pos + size_usize].to_vec();
        entries_map.insert(name.clone(), contents);
        pos += size_usize;
    }

    // Construir lista de entradas
    let entry_list: Vec<PackageEntry> = entries_info
        .iter()
        .map(|(name, size, crc)| {
            let size_u64 = *size as u64;
            PackageEntry {
                path: RelPath::new(name).unwrap(),
                size: size_u64,
                crc32: Checksum(*crc as i32),
            }
        })
        .collect();

    Ok(Box::new(GmaReader {
        entries: entries_map,
        entry_list,
    }))
}

pub struct GmaReader {
    entries: HashMap<String, Vec<u8>>,
    entry_list: Vec<PackageEntry>,
}

impl PackageReader for GmaReader {
    fn entries(&self) -> Result<Vec<PackageEntry>, PackageError> {
        Ok(self.entry_list.clone())
    }

    fn read(&self, path: &RelPath) -> Result<Vec<u8>, PackageError> {
        self.entries
            .get(path.as_str())
            .cloned()
            .ok_or_else(|| PackageError::NotFound(path.as_str().to_string()))
    }
}

/// Construye en memoria un paquete GMA con las entradas dadas.
///
/// Cierra el archivo con el CRC32 de todo el contenido anterior, como exige
/// el formato (P4-T02).
pub fn build_gma(
    files: &[(RelPath, Vec<u8>)],
    name: &str,
    description: &str,
    author: &str,
) -> Result<Vec<u8>, PackageError> {
    let entries: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), contents.as_slice()))
        .collect();

    let mut all_data = Vec::new();

    // Cabecera GMAD
    all_data.extend_from_slice(b"GMAD");
    all_data.extend_from_slice(&1u8.to_le_bytes()); // versión
    all_data.extend_from_slice(&0u64.to_le_bytes()); // steamid
    all_data.extend_from_slice(&0u64.to_le_bytes()); // timestamp

    // Lista de cadenas requeridas (vacía: solo terminador)
    all_data.push(0);

    // name, description, author (cada una terminada en 0)
    all_data.extend_from_slice(name.as_bytes());
    all_data.push(0);
    all_data.extend_from_slice(description.as_bytes());
    all_data.push(0);
    all_data.extend_from_slice(author.as_bytes());
    all_data.push(0);

    // addonVersion i32
    all_data.extend_from_slice(&1i32.to_le_bytes());

    // Entradas + datos concatenados
    let mut file_data = Vec::new();
    for (i, (entry_path, contents)) in entries.iter().enumerate() {
        // Número de entrada (empezando en 1)
        all_data.extend_from_slice(&((i as u32 + 1).to_le_bytes()));
        // Ruta (cstring)
        all_data.extend_from_slice(entry_path.as_bytes());
        all_data.push(0);
        // Tamaño i64
        all_data.extend_from_slice(&(contents.len() as i64).to_le_bytes());
        // CRC u32
        all_data.extend_from_slice(&crc32(contents).to_le_bytes());

        file_data.extend_from_slice(contents);
    }
    // Número 0 = fin de entradas
    all_data.extend_from_slice(&0u32.to_le_bytes());

    // Datos de archivos concatenados
    all_data.extend_from_slice(&file_data);

    // CRC32 final sobre todo el contenido anterior
    let trailing = crc32(&all_data);
    all_data.extend_from_slice(&trailing.to_le_bytes());

    Ok(all_data)
}

/// Escritor GMA que implementa el puerto `PackageWriter`.
#[derive(Debug, Clone, Default)]
pub struct GmaWriter {
    pub title: String,
    pub description: String,
    pub author: String,
}

impl PackageWriter for GmaWriter {
    fn pack(&self, files: &[(RelPath, Vec<u8>)], out: &mut dyn Write) -> Result<(), PackageError> {
        let bytes = build_gma(files, &self.title, &self.description, &self.author)?;
        out.write_all(&bytes).map_err(PackageError::Io)
    }
}

/// Escribe un paquete GMA con las entradas dadas.
///
/// `entries` es una lista de (nombre de ruta relativa, contenido).
/// `name`, `description` y `author` son los metadatos del addon.
///
/// Todas las rutas se validan con `RelPath` (no absolutas, sin traversal `..`).
pub fn write_gma(
    path: &Path,
    entries: &[(&str, &[u8])],
    name: &str,
    description: &str,
    author: &str,
) -> Result<(), PackageError> {
    let mut files = Vec::with_capacity(entries.len());
    for (entry_path, contents) in entries {
        let rel = RelPath::new(entry_path).map_err(PackageError::UnsafePath)?;
        files.push((rel, contents.to_vec()));
    }
    let bytes = build_gma(&files, name, description, author)?;
    fs::write(path, &bytes).map_err(PackageError::Io)?;
    Ok(())
}

/// CRC32 (polinomio 0xEDB88320, reflectado) usado por VPK y GMA.
fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 == 1 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}
