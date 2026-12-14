#![allow(dead_code)]

//! cr-gui::theme — tema oscuro/claro para egui.

use egui::Visuals;

/// Aplica el tema a un contexto de egui.
pub fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    let visuals = if dark_mode {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    ctx.set_visuals(visuals);
}
