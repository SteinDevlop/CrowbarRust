//! cr-gui::theme — lógica de tema y persistencia de configuración (F-21).
//!
//! Proporciona `ThemeSettings` (elección de tema aplicable a `egui`) y
//! `TomlSettingsStore`, una implementación de `cr_app::tools::SettingsStore`
//! que lee/escribe `settings.toml`.

use cr_app::ports::StoreError;
use cr_app::tools::{Settings, SettingsStore, ThemeChoice};
use std::path::PathBuf;

/// Elección de tema aplicable a la interfaz de egui.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeSettings {
    /// Tema del sistema (delega en egui).
    #[default]
    System,
    /// Tema claro.
    Light,
    /// Tema oscuro.
    Dark,
}

impl From<ThemeChoice> for ThemeSettings {
    fn from(choice: ThemeChoice) -> Self {
        match choice {
            ThemeChoice::System => ThemeSettings::System,
            ThemeChoice::Light => ThemeSettings::Light,
            ThemeChoice::Dark => ThemeSettings::Dark,
        }
    }
}

impl From<ThemeSettings> for ThemeChoice {
    fn from(settings: ThemeSettings) -> Self {
        match settings {
            ThemeSettings::System => ThemeChoice::System,
            ThemeSettings::Light => ThemeChoice::Light,
            ThemeSettings::Dark => ThemeChoice::Dark,
        }
    }
}

/// Aplica el tema a un contexto de egui.
pub fn apply_theme(ctx: &egui::Context, settings: ThemeSettings) {
    match settings {
        ThemeSettings::System => {
            ctx.set_visuals(egui::Visuals::default());
        }
        ThemeSettings::Light => {
            ctx.set_visuals(egui::Visuals::light());
        }
        ThemeSettings::Dark => {
            ctx.set_visuals(egui::Visuals::dark());
        }
    }
}

/// Almacén de configuración basado en TOML.
#[derive(Debug, Clone, Default)]
pub struct TomlSettingsStore {
    path: Option<PathBuf>,
}

impl TomlSettingsStore {
    /// Crea un almacén que lee/escribe en `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
        }
    }

    /// Ruta por defecto en el directorio temporal del SO.
    pub fn default_path() -> PathBuf {
        std::env::temp_dir().join("crowbarrust_settings.toml")
    }
}

impl SettingsStore for TomlSettingsStore {
    fn load(&self) -> Result<Settings, StoreError> {
        let path = self.path.clone().unwrap_or_else(Self::default_path);
        if !path.exists() {
            return Ok(Settings {
                games: Vec::new(),
                theme: ThemeChoice::System,
            });
        }
        let contents = std::fs::read_to_string(&path).map_err(|e| StoreError {
            path: path.to_string_lossy().to_string(),
            message: e.to_string(),
        })?;
        toml::from_str(&contents).map_err(|e| StoreError {
            path: path.to_string_lossy().to_string(),
            message: e.to_string(),
        })
    }

    fn save(&self, settings: &Settings) -> Result<(), StoreError> {
        let path = self.path.clone().unwrap_or_else(Self::default_path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| StoreError {
                path: parent.to_string_lossy().to_string(),
                message: e.to_string(),
            })?;
        }
        let contents = toml::to_string(settings).map_err(|e| StoreError {
            path: path.to_string_lossy().to_string(),
            message: e.to_string(),
        })?;
        std::fs::write(&path, contents).map_err(|e| StoreError {
            path: path.to_string_lossy().to_string(),
            message: e.to_string(),
        })
    }
}
