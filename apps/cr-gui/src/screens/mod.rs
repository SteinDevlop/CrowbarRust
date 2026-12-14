//! cr-gui::screens — pantallas de la GUI como view-models testeables.
//!
//! Cada pantalla expone estado (rutas, estado del trabajo, eventos) y un
//! método `show` para dibujar con `egui`. La lógica de negocio se delega
//! en los casos de uso de `cr-app`.

pub mod decompile;
pub mod pack;
pub mod unpack;

pub use decompile::DecompileScreen;
pub use pack::PackScreen;
pub use unpack::UnpackScreen;
