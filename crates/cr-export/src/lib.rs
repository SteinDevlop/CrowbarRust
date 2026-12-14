//! cr-export — serialización a QC, SMD, VTA, VRD, DMX.
//!
//! Adaptador: implementa puertos de cr-app, no lee binarios.

pub mod error;
pub mod smod;

pub use error::ExportError;
