//! cr-package::vpk — lector y escritor de paquetes VPK (v44–49).

use cr_app::pack::PackageWriter;
use cr_app::package::{PackageEntry, PackageError, PackageReader};
use cr_app::ports::RelPath;
use cr_domain::ids::Checksum;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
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

/// Construye en memoria un paquete VPK v1 con las entradas dadas.
pub fn build_vpk(files: &[(RelPath, Vec<u8>)]) -> Result<Vec<u8>, PackageError> {
    let mut entry_data: Vec<(&str, u32, &[u8])> = Vec::new();
    for (path, contents) in files {
        entry_data.push((path.as_str(), crc32(contents), contents.as_slice()));
    }

    // Construir árbol de directorios (raíz, sin extensión ni carpeta)
    let mut dir_data = Vec::new();
    dir_data.push(0); // extensión vacía
    dir_data.push(0); // carpeta vacía (raíz)
    for (name, _, _) in &entry_data {
        dir_data.extend_from_slice(name.as_bytes());
        dir_data.push(0);
    }
    dir_data.push(0); // fin de nombres

    let dir_size = dir_data.len() as u32;
    let entry_start = 12 + dir_size as usize;

    // Construir archivo completo
    let mut all_data = Vec::new();
    all_data.extend_from_slice(&MAGIC.to_le_bytes());
    all_data.extend_from_slice(&1u32.to_le_bytes()); // versión v1
    all_data.extend_from_slice(&dir_size.to_le_bytes());
    all_data.extend_from_slice(&dir_data);

    // Entradas + datos de archivos
    let entry_bytes_len = entry_data.len() * 20;
    let mut offset = (entry_start + entry_bytes_len) as u32;
    let mut entry_bytes = Vec::new();
    for (_, crc, contents) in &entry_data {
        entry_bytes.extend_from_slice(&crc.to_le_bytes());
        entry_bytes.extend_from_slice(&1u16.to_le_bytes()); // preload
        entry_bytes.extend_from_slice(&0x7FFFu16.to_le_bytes()); // archiveIndex = mismo archivo
        entry_bytes.extend_from_slice(&offset.to_le_bytes());
        entry_bytes.extend_from_slice(&(contents.len() as u32).to_le_bytes());
        entry_bytes.extend_from_slice(&0xFFFFu16.to_le_bytes()); // terminator
        entry_bytes.extend_from_slice(&1u16.to_le_bytes()); // preload again
        offset += contents.len() as u32;
    }
    all_data.extend_from_slice(&entry_bytes);
    for (_, _, contents) in &entry_data {
        all_data.extend_from_slice(contents);
    }

    Ok(all_data)
}

/// Escritor VPK que implementa el puerto `PackageWriter`.
///
/// Escribe un único archivo VPK v1. Si `split_size` es `Some`, devuelve un
/// error en lugar de ignorarlo silenciosamente (el formato dividido
/// `_NNN.vpk` requiere múltiples salidas y no está implementado).
#[derive(Debug, Clone, Copy, Default)]
pub struct VpkWriter {
    pub split_size: Option<u64>,
}

impl PackageWriter for VpkWriter {
    fn pack(&self, files: &[(RelPath, Vec<u8>)], out: &mut dyn Write) -> Result<(), PackageError> {
        if let Some(size) = self.split_size {
            return Err(PackageError::InvalidInput(format!(
                "split VPK (split_size = {size} bytes) no está implementado: VPK de archivo único solo"
            )));
        }
        let bytes = build_vpk(files)?;
        out.write_all(&bytes).map_err(PackageError::Io)
    }
}

/// Escribe un paquete VPK v1 con las entradas dadas.
///
/// `entries` es una lista de (nombre de ruta relativa, contenido). Todas las
/// rutas se validan con `RelPath` (no absolutas, sin traversal `..`).
pub fn write_vpk(path: &Path, entries: &[(&str, &[u8])]) -> Result<(), PackageError> {
    let mut files = Vec::with_capacity(entries.len());
    for (name, contents) in entries {
        let rel = RelPath::new(name).map_err(PackageError::UnsafePath)?;
        files.push((rel, contents.to_vec()));
    }
    let bytes = build_vpk(&files)?;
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
