#![allow(unused_imports)]

//! cr-gui::screens — pantallas de la GUI como view-models testeables.
//!
//! Cada pantalla expone estado (rutas, estado del trabajo, eventos) y un
//! método `show` para dibujar con `egui`. La lógica de negocio se delega
//! en los casos de uso de `cr-app`.

pub mod autorig;
pub mod check;
pub mod compile;
pub mod decompile;
pub mod games;
pub mod inspect;
pub mod options;
pub mod pack;
pub mod texture;
pub mod unpack;
pub mod view;

pub use autorig::AutorigScreen;
pub use check::CheckScreen;
pub use compile::CompileScreen;
pub use decompile::DecompileScreen;
pub use games::GamesScreen;
pub use inspect::InspectScreen;
pub use options::OptionsScreen;
pub use pack::PackScreen;
pub use texture::TextureScreen;
pub use unpack::UnpackScreen;
pub use view::ViewScreen;
