//! cr-app — casos de uso y puertos.
//!
//! Depende solo de cr-domain.

pub mod decompile;
pub mod domain;
pub mod ports;
pub mod progress;
pub mod registry;

pub use ports::{
    CancelToken, Companion, DecodeError, Decoded, ExportError, ExportOptions, ExportedFile,
    FileStore, MdlVersion, ModelDecoder, ModelExporter, ModelFiles, ModelSource, ProgressEvent,
    ProgressSink, RelPath, StoreError,
};
pub use registry::DecoderRegistry;
