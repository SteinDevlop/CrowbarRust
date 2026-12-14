#![allow(dead_code)]

//! cr-gui::screens::options — pantalla de opciones y tema (F-21).
//!
//! View-model sin `egui`: permite elegir el tema de la interfaz y guardar la
//! configuración mediante `SettingsStore`.

use crate::theme::{ThemeSettings, TomlSettingsStore};
use cr_app::tools::{Settings, SettingsStore, ThemeChoice};

/// Pantalla de opciones de la aplicación.
pub struct OptionsScreen {
    theme: ThemeSettings,
    store: TomlSettingsStore,
}

impl OptionsScreen {
    pub fn new() -> Self {
        Self {
            theme: ThemeSettings::System,
            store: TomlSettingsStore::default(),
        }
    }

    pub fn with_store(store: TomlSettingsStore) -> Self {
        Self {
            theme: ThemeSettings::System,
            store,
        }
    }

    pub fn theme(&self) -> ThemeChoice {
        self.theme.into()
    }

    pub fn set_theme(&mut self, choice: ThemeChoice) {
        self.theme = ThemeSettings::from(choice);
    }

    pub fn load_settings(&mut self) -> Result<(), String> {
        let settings = self.store.load().map_err(|e| format!("{e:?}"))?;
        self.theme = ThemeSettings::from(settings.theme);
        Ok(())
    }

    pub fn save_settings(&self) -> Result<(), String> {
        let settings = Settings {
            games: Vec::new(),
            theme: self.theme.into(),
        };
        self.store.save(&settings).map_err(|e| format!("{e:?}"))
    }

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Opciones");
        ui.separator();

        ui.label("Tema de la interfaz:");
        ui.horizontal(|ui| {
            if ui
                .radio_value(&mut self.theme, ThemeSettings::System, "Sistema")
                .clicked()
            {
                ui.ctx().set_visuals(egui::Visuals::default());
            }
            if ui
                .radio_value(&mut self.theme, ThemeSettings::Light, "Claro")
                .clicked()
            {
                ui.ctx().set_visuals(egui::Visuals::light());
            }
            if ui
                .radio_value(&mut self.theme, ThemeSettings::Dark, "Oscuro")
                .clicked()
            {
                ui.ctx().set_visuals(egui::Visuals::dark());
            }
        });

        ui.separator();

        if ui.button("Guardar configuración").clicked() {
            if let Err(e) = self.save_settings() {
                ui.colored_label(egui::Color32::RED, format!("Error al guardar: {e:?}"));
            } else {
                ui.label("Configuración guardada.");
            }
        }

        if ui.button("Cargar configuración").clicked() {
            if let Err(e) = self.load_settings() {
                ui.colored_label(egui::Color32::RED, format!("Error al cargar: {e:?}"));
            } else {
                ui.label("Configuración cargada.");
            }
        }

        ui.separator();
        ui.label(format!("Tema actual: {:?}", self.theme()));
    }
}

impl Default for OptionsScreen {
    fn default() -> Self {
        Self::new()
    }
}
