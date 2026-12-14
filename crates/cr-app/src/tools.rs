//! cr-app::tools — casos de uso y puertos para herramientas externas.
//!
//! Define los tipos de dominio para ejecutar herramientas de juego
//! (studiomdl, HLMV, Hammer, el juego) nativamente o mediante Proton.

use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

/// Motor de juego soportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Engine {
    GoldSource,
    Source,
}

/// Configuración de un juego detectada en una biblioteca de Steam.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSetup {
    pub name: String,
    pub engine: Engine,
    pub game_dir: PathBuf,
    pub studiomdl: PathBuf,
    pub model_viewer: Option<PathBuf>,
    pub mapping_tool: Option<PathBuf>,
    pub executable: Option<PathBuf>,
    pub app_id: Option<u32>,
}

/// Comando a ejecutar: programa, argumentos (como `OsString` para preservar
/// rutas con espacios), directorio de trabajo y variables de entorno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCommand {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub working_dir: Option<PathBuf>,
    pub env: Vec<(OsString, OsString)>,
}

/// Errores de ejecución de herramientas.
#[derive(Debug)]
pub enum ToolError {
    NotFound(PathBuf),
    Failed(i32),
    Reported(String),
    Cancelled,
    Io(std::io::Error),
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolError::NotFound(path) => write!(f, "tool not found: {}", path.display()),
            ToolError::Failed(code) => write!(f, "tool failed with exit code {code}"),
            ToolError::Reported(msg) => write!(f, "tool reported: {msg}"),
            ToolError::Cancelled => write!(f, "tool cancelled"),
            ToolError::Io(e) => write!(f, "tool I/O error: {e}"),
        }
    }
}

impl std::error::Error for ToolError {}

/// Puerto: ejecuta una herramienta externa.
pub trait ToolRunner: Send + Sync {
    fn run(
        &self,
        command: &ToolCommand,
        progress: &dyn crate::ports::ProgressSink,
        cancel: &crate::unpack::SkipFlag,
    ) -> Result<(), ToolError>;
}

/// Configuración persistente del usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub games: Vec<GameSetup>,
    pub theme: ThemeChoice,
}

/// Elección de tema de la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

/// Puerto: lectura y escritura de configuración persistente.
pub trait SettingsStore {
    fn load(&self) -> Result<Settings, crate::ports::StoreError>;
    fn save(&self, settings: &Settings) -> Result<(), crate::ports::StoreError>;
}
