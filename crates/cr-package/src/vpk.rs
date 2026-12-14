//! cr-package::vpk — lector de paquetes VPK (v44–49).

use cr_app::package::{PackageEntry, PackageError, PackageReader};
use cr_app::ports::RelPath;
use cr_domain::ids::Checksum;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const MAGIC: u32 = 0x55AA1234;

pub fn open(path: &Path) -> Result<Box<dyn PackageReader>, PackageError> {
    let data = fs::read(path).map_err(PackageError::Io)?;
    if data.len() < 8 || u32::from_le_bytes(data[0..4].try_into().unwrap()) != MAGIC {
        return Err(PackageError::UnknownFormat);
    }
    let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
    match version {
        1 => Ok(Box::new(VpkV1::parse(&data)?)),
        _ => Err(PackageError::UnknownFormat),
    }
}

struct VpkV1 {
    entries: HashMap<String, Vec<u8>>,
    entry_list: Vec<PackageEntry>,
}

impl VpkV1 {
    fn parse(data: &[u8]) -> Result<Self, PackageError> {
        let dir_size = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if 12 + dir_size > data.len() {
            return Err(PackageError::Corrupt {
                offset: 8,
                reason: "directory size exceeds file",
            });
        }
        let dir_data = &data[12..12 + dir_size];

        // Parsear árbol de directorios: extensión, carpeta, nombres hasta vacío
        let mut pos = 0;
        let _ext = parse_cstring(dir_data, &mut pos)?; // extensión (vacía = raíz)
        let _folder = parse_cstring(dir_data, &mut pos)?; // carpeta (vacía = raíz)

        // Leer nombres hasta cadena vacía
        let mut names = Vec::new();
        loop {
            let name = parse_cstring(dir_data, &mut pos)?;
            if name.is_empty() {
                break;
            }
            names.push(name);
        }

        // Leer entradas desde data (después del árbol), no desde dir_data
        let entry_start = 12 + dir_size;
        let mut entries_info: Vec<(String, u32, u32, u32)> = Vec::new();
        let mut entry_pos = entry_start;
        for name in &names {
            if entry_pos + 20 > data.len() {
                return Err(PackageError::Corrupt {
                    offset: entry_pos as u64,
                    reason: "entry data exceeds file",
                });
            }
            let crc = u32::from_le_bytes(data[entry_pos..entry_pos + 4].try_into().unwrap());
            let _preload =
                u16::from_le_bytes(data[entry_pos + 4..entry_pos + 6].try_into().unwrap());
            let archive_index =
                u16::from_le_bytes(data[entry_pos + 6..entry_pos + 8].try_into().unwrap());
            let offset =
                u32::from_le_bytes(data[entry_pos + 8..entry_pos + 12].try_into().unwrap());
            let length =
                u32::from_le_bytes(data[entry_pos + 12..entry_pos + 16].try_into().unwrap());
            let _terminator =
                u16::from_le_bytes(data[entry_pos + 16..entry_pos + 18].try_into().unwrap());
            let _preload2 =
                u16::from_le_bytes(data[entry_pos + 18..entry_pos + 20].try_into().unwrap());
            entry_pos += 20;

            if archive_index != 0x7FFF {
                return Err(PackageError::UnknownFormat);
            }

            if offset as usize + length as usize > data.len() {
                return Err(PackageError::Corrupt {
                    offset: offset as u64,
                    reason: "entry exceeds file data",
                });
            }

            entries_info.push((name.clone(), crc, offset, length));
        }

        // Leer contenidos reales
        let mut contents_map: HashMap<String, Vec<u8>> = HashMap::new();
        for (name, _crc, offset, length) in &entries_info {
            let contents = data[*offset as usize..(*offset as usize + *length as usize)].to_vec();
            contents_map.insert(name.clone(), contents);
        }

        // Construir lista de entradas con tamaños
        let entry_list: Vec<PackageEntry> = entries_info
            .iter()
            .map(|(name, crc, _offset, _length)| {
                let size = contents_map.get(name).map(|c| c.len() as u64).unwrap_or(0);
                PackageEntry {
                    path: RelPath::new(name).unwrap(),
                    size,
                    crc32: Checksum(*crc as i32),
                }
            })
            .collect();

        Ok(Self {
            entries: contents_map,
            entry_list,
        })
    }
}

impl PackageReader for VpkV1 {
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

fn parse_cstring(data: &[u8], pos: &mut usize) -> Result<String, PackageError> {
    let start = *pos;
    while *pos < data.len() && data[*pos] != 0 {
        *pos += 1;
    }
    if *pos >= data.len() {
        return Err(PackageError::Corrupt {
            offset: start as u64,
            reason: "unterminated cstring",
        });
    }
    let s = String::from_utf8(data[start..*pos].to_vec()).map_err(|_| PackageError::Corrupt {
        offset: start as u64,
        reason: "invalid UTF-8 in cstring",
    })?;
    *pos += 1;
    Ok(s)
}
