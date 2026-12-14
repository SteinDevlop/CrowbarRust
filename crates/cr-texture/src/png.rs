//! cr-texture::png — codificación de imágenes RGBA a PNG.
//!
//! F-17: la vista previa VTF se materializa exportando el mip decodificado a
//! PNG. Usa la crate `image` limitada al códec PNG.

use cr_app::texture::RgbaImage;
use image::ImageEncoder;
use image::codecs::png::PngEncoder;

/// Error de codificación PNG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PngError(String);

impl std::fmt::Display for PngError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "png encode error: {}", self.0)
    }
}

impl std::error::Error for PngError {}

/// Codifica una imagen RGBA en bytes PNG.
pub fn encode(image: &RgbaImage) -> Result<Vec<u8>, PngError> {
    let mut out = Vec::new();
    let encoder = PngEncoder::new(&mut out);
    encoder
        .write_image(
            &image.pixels,
            image.width,
            image.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| PngError(e.to_string()))?;
    Ok(out)
}
