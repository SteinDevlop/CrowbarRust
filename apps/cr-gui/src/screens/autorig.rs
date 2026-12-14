#![allow(dead_code)]

//! cr-gui::screens::autrig — pantalla "Autorig" (R-09, Q-02).

use crate::{card, screen_title};

pub struct AutorigScreen;

impl Default for AutorigScreen {
    fn default() -> Self {
        Self
    }
}

impl AutorigScreen {
    pub fn new() -> Self {
        Self
    }

    pub fn show(&mut self, ui: &mut egui::Ui, _state: &mut crate::app_state::AppState) {
        screen_title(ui, "Autorig");
        ui.separator();

        card(ui, |ui| {
            ui.label("Autorigger");
            ui.separator();

            ui.label("Categorías disponibles:");
            ui.label("• Personajes");
            ui.label("• Armas");
            ui.label("• Objetos misceláneos");

            ui.separator();

            ui.label(
                egui::RichText::new("Estado: No disponible")
                    .color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)),
            );
            ui.label("Sin botones activos (pendiente de implementación en fase futura).");
        });
    }
}
