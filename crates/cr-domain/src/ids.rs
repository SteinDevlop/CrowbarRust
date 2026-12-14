//! cr-domain::ids — identificadores con significado propio (newtypes).

/// Versión de MDL. Un newtype (no `enum`) para que soportar otra versión no
/// modifique el dominio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MdlVersion(pub u32);

/// Checksum de un archivo asociado (VVD, PHY, ANI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Checksum(pub i32);

/// Índice de hueso dentro de un modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BoneIndex(pub usize);
