//! cr-game — detección de juegos y bibliotecas de Steam.

pub mod game_files;
pub mod keyvalues;
pub mod search;
pub mod search_paths;
pub mod setup;
pub mod steam;

pub use keyvalues::*;
pub use search::*;
pub use search_paths::SearchPaths;
pub use setup::*;
pub use steam::*;
