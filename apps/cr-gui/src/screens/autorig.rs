//! cr-gui::screens::autorig — pantalla del autorigger (R-09, Q-02).
//!
//! Placeholder sin lógica ejecutable. Muestra las tres categorías y el texto
//! «No disponible»; sin botones activos.

#![allow(dead_code)]

/// Pantalla del autorigger (no disponible).
#[derive(Default)]
pub struct AutorigScreen;

impl AutorigScreen {
    pub fn new() -> Self {
        Self
    }

    /// Número de categorías mostradas (personajes, armas, objetos misceláneos).
    pub fn category_count(&self) -> usize {
        3
    }

    /// `true` si hay botones activos. Siempre `false` (placeholder).
    pub fn has_active_buttons(&self) -> bool {
        false
    }

    /// Estado de disponibilidad. Siempre "No disponible".
    pub fn status(&self) -> &str {
        "No disponible"
    }

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Dibujo con egui en P5-T05.
    }
}
