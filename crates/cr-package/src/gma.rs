//! cr-package::gma — lector de paquetes GMA (Garry's Mod Addon).

use cr_app::package::{PackageEntry, PackageError, PackageReader};
use cr_app::ports::RelPath;
use cr_domain::ids::Checksum;
use std::collections::HashMap;
use std::fs;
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
