//! cr-app::texture — puertos de decodificación de texturas (F-17).

/// Imagen RGBA con 8 bits por canal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    /// Píxeles en orden R,G,B,A. Longitud = `width * height * 4`.
    pub pixels: Vec<u8>,
}

/// Error de decodificación de una textura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureError {
    /// Los bytes no son un VTF válido.
    NotVtf,
    /// El formato de imagen no está soportado.
    Unsupported(u32),
    /// Los datos están truncados o las dimensiones son absurdas.
    Truncated,
}

/// Puerto: decodifica una textura a RGBA.
pub trait TextureDecoder: Send + Sync {
    fn decode(&self, bytes: &[u8]) -> Result<RgbaImage, TextureError>;
}
