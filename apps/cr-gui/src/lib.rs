#![allow(dead_code)]
#![allow(clippy::new_without_default)]

//! cr-gui — binario de escritorio de CrowbarRust.
//! Punto de entrada. La lógica de negocio vive en cr-app; cr-gui solo conecta
//! casos de uso con la interfaz de egui/eframe, siguiendo el design system del mockup.

pub mod app_state;
pub mod screens;
mod strings;
mod theme;

// ── Widgets reexportados desde la raíz del crate ──────────────────────────

/// Tarjeta simple con borde.
pub fn card(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default().show(ui, |ui| contents(ui));
}

/// Título de pantalla.
pub fn screen_title(ui: &mut egui::Ui, text: &str) {
    ui.heading(egui::RichText::new(text).size(18.0).strong());
}

/// Input de texto.
pub fn text_input(ui: &mut egui::Ui, text: &mut String, hint: &str) -> egui::Response {
    ui.add(egui::TextEdit::singleline(text).hint_text(hint))
}

/// Selector desplegable.
pub fn dropdown(ui: &mut egui::Ui, items: &[&str], selected: &mut usize) -> egui::Response {
    let current = items.get(*selected).copied().unwrap_or("");
    egui::ComboBox::from_label("")
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (i, item) in items.iter().enumerate() {
                ui.selectable_value(selected, i, *item);
            }
        })
        .response
}

/// Checkbox.
pub fn checkbox(ui: &mut egui::Ui, checked: &mut bool, text: &str) -> egui::Response {
    ui.checkbox(checked, text)
}

/// Botón primario.
pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(
        egui::RichText::new(text).strong().size(13.0),
    ))
}

/// Botón secundario.
pub fn secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(egui::RichText::new(text).size(13.0)))
}

/// Botón deshabilitado.
pub fn disabled_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add_enabled(
        false,
        egui::Button::new(egui::RichText::new(text).size(13.0)),
    )
}

/// Etiqueta de campo.
pub fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(13.0).weak());
}

/// Selector de archivo.
pub fn file_picker(ui: &mut egui::Ui, label: &str, path: &mut String, mode: rfd::FileDialog) {
    ui.horizontal(|ui| {
        ui.label(label);
        text_input(ui, path, "Ruta...");
        if ui.button("Examinar...").clicked()
            && let Some(p) = mode.clone().pick_file()
        {
            *path = p.to_string_lossy().to_string();
        }
    });
}

/// Etiqueta mono para rutas.
pub fn mono_label(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).monospace().size(12.0));
}

/// Separador visual.
pub fn separator(ui: &mut egui::Ui) {
    ui.separator();
}

pub use app_state::{
    AppState, JobState, TomlSettingsStore, check_model_impl, compile_model_impl,
    decompile_model_impl, inspect_model_impl, pack_folder_impl, unpack_package_impl,
    view_model_impl,
};
pub use screens::{
    AutorigScreen, CheckScreen, CompileScreen, DecompileScreen, GamesScreen, InspectScreen,
    OptionsScreen, PackScreen, TextureScreen, UnpackScreen, ViewScreen,
};
pub use theme::apply_theme;
