#![allow(dead_code)]

//! cr-gui::screens::autorig — pantalla del autorigger (R-09, Q-02).
//!
//! Placeholder sin lógica ejecutable. Muestra las tres categorías y el texto
//! «No disponible»; sin botones activos.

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

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Autorigger");
        ui.separator();

        ui.label("Categorías disponibles:");
        ui.label("• Personajes");
        ui.label("• Armas");
        ui.label("• Objetos misceláneos");

        ui.separator();
        ui.label(format!("Estado: {}", self.status()));
        ui.label("Sin botones activos (pendiente de implementación en fase futura).");
    }
}
