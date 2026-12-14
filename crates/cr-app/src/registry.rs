//! cr-app::registry — registro de decodificadores por versión de MDL.

use crate::ports::{MdlVersion, ModelDecoder};

/// Registro de decodificadores, indexado por versión de MDL.
#[derive(Default)]
pub struct DecoderRegistry {
    decoders: Vec<Box<dyn ModelDecoder>>,
}

impl DecoderRegistry {
    pub fn new(decoders: Vec<Box<dyn ModelDecoder>>) -> Self {
        Self { decoders }
    }

    pub fn find(&self, version: MdlVersion) -> Option<&dyn ModelDecoder> {
        self.decoders
            .iter()
            .find(|d| d.supports(version))
            .map(|d| d.as_ref())
    }

    pub fn versions(&self) -> Vec<MdlVersion> {
        self.decoders
            .iter()
            .flat_map(|d| d.versions().to_vec())
            .collect()
    }
}
