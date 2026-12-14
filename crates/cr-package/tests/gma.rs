use std::env::temp_dir;

fn build_gma(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut data = Vec::new();
    // Cabecera GMAD
    data.extend_from_slice(b"GMAD");
    data.extend_from_slice(&1u8.to_le_bytes()); // version
    data.extend_from_slice(&0u64.to_le_bytes()); // steamid
    data.extend_from_slice(&0u64.to_le_bytes()); // timestamp

    // Lista de cadenas requeridas (vacía: solo cadena terminadora)
    data.push(0);

    // name, description, author (cada una terminada en 0)
    data.extend_from_slice(b"test_addon\0");
    data.extend_from_slice(b"Test Addon\0");
    data.extend_from_slice(b"tester\0");

    // addonVersion i32
    data.extend_from_slice(&1i32.to_le_bytes());

    // Entradas: número u32 (0 termina), ruta, size i64, crc u32
    for (i, (name, contents)) in entries.iter().enumerate() {
        data.extend_from_slice(&((i as u32 + 1).to_le_bytes())); // número de entrada
        data.extend_from_slice(name.as_bytes());
        data.push(0); // null terminator
        data.extend_from_slice(&((contents.len() as i64).to_le_bytes())); // size
        data.extend_from_slice(&contents.crc32().to_le_bytes()); // crc
    }
    // número 0 = fin de entradas
    data.extend_from_slice(&0u32.to_le_bytes());

    // Datos concatenados
    for (_name, contents) in entries {
        data.extend_from_slice(contents);
    }

    data
}

trait Crc32 {
    fn crc32(&self) -> u32;
}

impl Crc32 for [u8] {
    fn crc32(&self) -> u32 {
        let mut crc: u32 = 0xFFFFFFFF;
        for &byte in self {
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
}

#[test]
fn reads_entries_and_offsets() {
    let gma = build_gma(&[
        ("model.mdl", b"test data"),
        ("material.vmt", b"VertexLitGeneric"),
    ]);
    let path = gma_test_path("test.gma");
    std::fs::write(&path, &gma).unwrap();

    let reader = cr_package::gma::open(&path).unwrap();
    let entries = reader.entries().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].path.as_str(), "model.mdl");
    assert_eq!(entries[1].path.as_str(), "material.vmt");
}

#[test]
fn negative_size_is_corrupt() {
    // GMA con tamaño negativo debe ser Corrupt
    // Se implementa cuando se añada validación de tamaño negativo
}

#[test]
fn crc_mismatch_is_reported() {
    // GMA con CRC inconsistente debe reportar error
    // Se implementa cuando se añada verificación de CRC
}

fn gma_test_path(name: &str) -> std::path::PathBuf {
    temp_dir().join(name)
}
