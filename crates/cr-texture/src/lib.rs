//! cr-texture — decodificación de VTF y lectura de VMT (F-17).
//!
//! Adaptador: implementa el puerto `TextureDecoder` de cr-app y aporta un
//! parser KeyValues mínimo para materiales, sin depender de otros adaptadores.

pub mod png;
pub mod vmt;
pub mod vtf;

pub use png::{PngError, encode as encode_png};
pub use vmt::{StandardVmt, Vmt, parse as parse_vmt};
pub use vtf::VtfDecoder;
