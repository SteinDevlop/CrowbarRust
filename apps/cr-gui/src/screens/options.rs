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

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Dibujo con egui en P5-T05.
    }
}

impl Default for OptionsScreen {
    fn default() -> Self {
        Self::new()
    }
}
