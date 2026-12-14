//! cr-gui::strings — textos de interfaz centralizados para traducción.
//!
//! Los títulos y etiquetas se usarán en las pantallas de P5-T02 a P5-T04.

/// Títulos de pantallas.
#[allow(dead_code)]
pub mod title {
    pub const APP: &str = "CrowbarRust";
    pub const DECOMPILE: &str = "Descompilar";
    pub const UNPACK: &str = "Desempaquetar";
    pub const PACK: &str = "Empaquetar";
    pub const GAMES: &str = "Juegos";
    pub const COMPILE: &str = "Compilar";
    pub const VIEW: &str = "Ver";
    pub const OPTIONS: &str = "Opciones";
    pub const INSPECT: &str = "Inspector";
    pub const CHECK: &str = "Revisión";
    pub const TEXTURE: &str = "Vista previa VTF";
    pub const AUTORIG: &str = "Autorigger";
}

/// Etiquetas comunes.
#[allow(dead_code)]
pub mod label {
    pub const INPUT: &str = "Entrada";
    pub const OUTPUT: &str = "Salida";
    pub const FORMAT: &str = "Formato";
    pub const GAME_DIR: &str = "Carpeta del juego";
    pub const MODEL: &str = "Modelo";
    pub const DARK_MODE: &str = "Modo oscuro";
}

/// Mensajes de estado.
#[allow(dead_code)]
pub mod status {
    pub const IDLE: &str = "Inactivo";
    pub const RUNNING: &str = "En curso…";
    pub const DONE: &str = "Completado";
    pub const FAILED: &str = "Error";
    pub const CANCELLED: &str = "Cancelado";
}
