//! cr-cli::texture — exportar la vista previa de un VTF a PNG (F-17).

use cr_app::texture::TextureDecoder;

/// Decodifica el VTF en `vtf` y escribe su mip mayor como PNG en `output`.
pub fn run(vtf: &str, output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let data = std::fs::read(vtf)?;
    let image = cr_texture::VtfDecoder
        .decode(&data)
        .map_err(|e| format!("cannot decode VTF: {e:?}"))?;
    let png = cr_texture::encode_png(&image).map_err(|e| e.to_string())?;
    std::fs::write(output, png)?;
    Ok(())
}
