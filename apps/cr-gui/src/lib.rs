//! cr-gui — shell de la aplicación de escritorio (Fase 5).
//!
//! Proporciona el armazón de la GUI, trabajos en segundo plano y la definición
//! de pantallas (`Screen`). La lógica de negocio vive en `cr-app`; `cr-gui`
//! solo conecta casos de uso con la interfaz.

#![allow(dead_code)]
#![allow(clippy::new_without_default)]

pub mod app;
pub mod job;
pub mod screens;
pub mod strings;
pub mod theme;

pub use app::AppContext;
pub use job::{Job, JobState};
pub use screens::{
    AutorigScreen, CheckScreen, CompileScreen, DecompileScreen, GamesScreen, InspectScreen,
    OptionsScreen, PackScreen, TextureScreen, UnpackScreen, ViewScreen,
};
pub use theme::{ThemeSettings, TomlSettingsStore, apply_theme};

/// Pantalla de la GUI.
///
/// Cada pantalla es un view-model sin `egui` (testeable) más una función de
/// dibujo. Los casos de uso corren en un hilo y envían eventos por canal.
#[allow(dead_code)]
pub trait Screen: Send {
    /// Título de la ventana o pestaña.
    fn title(&self) -> &'static str;

    /// Dibuja la pantalla en `ui` usando el contexto de la app.
    fn show(&mut self, ui: &mut egui::Ui, ctx: &mut AppContext);
}
