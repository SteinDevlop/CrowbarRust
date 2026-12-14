//! cr-cli::inspect — inspección de cabeceras MDL.
//!
//! F-18: muestra la información de la cabecera de un modelo MDL (IDST)
//! sin descompilarlo: versión, checksum, nombre, longitud, si es prop
//! estático y conteo/offset de huesos.

use std::path::Path;

/// Lee el archivo en `path` e imprime su cabecera MDL en stdout.
pub fn run(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let data = std::fs::read(Path::new(path))?;
    let header = cr_mdl::common::header::Header::read(&data)
        .map_err(|e| format!("cannot read MDL header: {e:?}"))?;

    println!("MDL: {}", header.name);
    println!("version: {}", header.version.0);
    println!("checksum: {}", header.checksum);
    println!("length: {}", header.length);
    println!("static_prop: {}", header.static_prop);
    println!("bones: {}", header.bone_count);
    println!("bone_offset: {}", header.bone_offset);

    Ok(())
}
