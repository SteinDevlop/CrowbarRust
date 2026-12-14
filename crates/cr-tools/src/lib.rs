//! cr-tools — ejecución de herramientas externas (studiomdl, HLMV, Hammer, juego).

pub mod job;
pub mod native;
pub mod proton;

pub use job::JobRunner;
pub use native::NativeRunner;
pub use proton::ProtonRunner;
