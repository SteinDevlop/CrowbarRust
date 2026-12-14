//! cr-app — casos de uso y puertos.
//!
//! Depende solo de cr-domain.

pub mod batch;
pub mod check;
pub mod decompile;
pub mod domain;
pub mod game_files;
pub mod inspect;
pub mod pack;
pub mod package;
pub mod ports;
pub mod progress;
pub mod registry;
pub mod texture;
pub mod tools;
pub mod unpack;

pub use batch::DecompileBatch;
pub use check::{
    CheckModel, Finding, MaterialRefs, ModelChecksums, ModelMaterials, VmtInfo, VmtParser,
};
pub use game_files::{FileLocation, GameFiles};
pub use inspect::{InspectModel, ModelInspector, ModelSummary};
pub use pack::{AtomicOutput, PackFolder, PackageWriter};
pub use package::{
    FolderFiles, PackageEntry, PackageError, PackageOpener, PackageReader, PackageSource,
};
pub use ports::{
    CancelToken, Companion, DecodeError, Decoded, ExportError, ExportOptions, ExportedFile,
    FileStore, ModelDecoder, ModelExporter, ModelFiles, ModelSource, ProgressEvent, ProgressSink,
    RelPath, StoreError,
};
pub use registry::DecoderRegistry;
pub use texture::{RgbaImage, TextureDecoder, TextureError};
pub use tools::{
    Engine, GameSetup, Settings, SettingsStore, ThemeChoice, ToolCommand, ToolError, ToolRunner,
};
pub use unpack::{SkipFlag, UnpackPackage, UnpackReport};
