//! cr-domain::path — rutas internas de paquetes con separador `/`.
//!
//! Rutas validadas: no vacías, no absolutas, sin traversal `..`.

/// Ruta interna de un paquete, siempre con separador `/`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RelPath(String);

/// Errores al construir una `RelPath`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathError {
    Empty,
    Absolute(String),
    Traversal(String),
}

impl RelPath {
    pub fn new(raw: &str) -> Result<Self, PathError> {
        if raw.is_empty() {
            return Err(PathError::Empty);
        }

        let normalized = raw.replace('\\', "/");

        if normalized.starts_with('/') || normalized.starts_with("C:") {
            return Err(PathError::Absolute(normalized));
        }

        for segment in normalized.split('/') {
            if segment == ".." {
                return Err(PathError::Traversal(normalized));
            }
        }

        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
