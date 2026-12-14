//! cr-gui::app — contexto compartido de la aplicación.

/// Contexto compartido entre pantallas.
///
/// Contiene estado global como el tema actual, rutas de configuración y
/// referencias a servicios compartidos.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct AppContext {
    /// Tema actual: `true` = oscuro, `false` = claro.
    pub dark_mode: bool,
}

impl AppContext {
    /// Crea un contexto con valores por defecto.
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }
}
