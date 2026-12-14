#![allow(dead_code)]
#![allow(clippy::new_without_default)]

//! cr-gui — shell de la aplicación de escritorio (Fase 5).
//!
//! Proporciona el armazón de la GUI, trabajos en segundo plano y la definición
//! de pantallas (`Screen`). La lógica de negocio vive en `cr-app`; `cr-gui`
//! solo conecta casos de uso con la interfaz.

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
