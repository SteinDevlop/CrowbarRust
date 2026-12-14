use cr_app::decompile::{DecompileError, load_model_files};
use cr_app::domain::Model;
use cr_app::ports::{
    CancelToken, DecodeError, ExportError, ExportOptions, ExportedFile, ModelDecoder,
    ModelExporter, ModelFiles, ModelSource, ProgressSink, RelPath, StoreError,
};

use std::collections::HashMap;
use std::sync::Mutex;

struct FakeSource {
    files: HashMap<String, Vec<u8>>,
}

impl ModelSource for FakeSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.files.get(path.as_str()).cloned())
    }

    fn list_models(&self, _recursive: bool) -> Result<Vec<RelPath>, StoreError> {
        Ok(vec![])
    }
}

struct FakeStore {
    written: Mutex<Vec<(String, Vec<u8>)>>,
}

impl cr_app::ports::FileStore for FakeStore {
    fn write(&self, path: &RelPath, contents: &[u8]) -> Result<(), StoreError> {
        self.written
            .lock()
            .unwrap()
            .push((path.as_str().to_string(), contents.to_vec()));
        Ok(())
    }
}

struct FakeSink {
    events: Mutex<Vec<cr_app::ports::ProgressEvent>>,
}

impl ProgressSink for FakeSink {
    fn report(&self, event: cr_app::ports::ProgressEvent) {
        self.events.lock().unwrap().push(event);
    }
}

struct FakeExporter;

impl ModelExporter for FakeExporter {
    fn export(
        &self,
        _model: &Model,
        _options: &ExportOptions,
    ) -> Result<Vec<ExportedFile>, ExportError> {
        Ok(vec![])
    }
}

#[test]
fn unknown_version_is_unsupported() {
    let source = FakeSource {
        files: HashMap::from([("model.mdl".to_string(), b"IDST\x63\x00\x00\x00".to_vec())]),
    };
    let registry = cr_app::registry::DecoderRegistry::new(vec![]);
    let exporter = &FakeExporter;
    let store = &FakeStore {
        written: Mutex::new(vec![]),
    };
    let sink = &FakeSink {
        events: Mutex::new(vec![]),
    };
    let cancel = &CancelToken::default();

    let _ = sink;
    let _ = cancel;

    let result = cr_app::decompile::DecompileModel {
        registry: &registry,
        exporter,
    }
    .execute(
        &source,
        &RelPath::new("model.mdl").unwrap(),
        store,
        &ExportOptions::default(),
    );

    assert!(matches!(
        result,
        Err(DecompileError::Decode(DecodeError::Unsupported(_)))
    ));
}

#[test]
fn loads_vtx_by_priority() {
    let source = FakeSource {
        files: HashMap::from([
            ("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
            ("model.dx80.vtx".to_string(), b"dx80".to_vec()),
            ("model.dx90.vtx".to_string(), b"dx90".to_vec()),
        ]),
    };
    let result = load_model_files(&source, &RelPath::new("model.mdl").unwrap()).unwrap();
    assert_eq!(result.vtx, Some(b"dx90".to_vec()));
}

struct FakeDecoder;

impl ModelDecoder for FakeDecoder {
    fn versions(&self) -> &[cr_app::ports::MdlVersion] {
        &[cr_app::ports::MdlVersion(1)]
    }

    fn decode(&self, _files: &ModelFiles) -> Result<cr_app::ports::Decoded, DecodeError> {
        Ok(cr_app::ports::Decoded {
            model: Model::default(),
            warnings: vec![],
        })
    }
}

struct WritingExporter;

impl ModelExporter for WritingExporter {
    fn export(
        &self,
        _model: &Model,
        _options: &ExportOptions,
    ) -> Result<Vec<ExportedFile>, ExportError> {
        Ok(vec![
            ExportedFile {
                path: RelPath::new("model.qc").unwrap(),
                contents: b"qc".to_vec(),
            },
            ExportedFile {
                path: RelPath::new("model.smd").unwrap(),
                contents: b"smd".to_vec(),
            },
        ])
    }
}

#[test]
fn writes_every_exported_file() {
    let source = FakeSource {
        files: HashMap::from([("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec())]),
    };
    let registry = cr_app::registry::DecoderRegistry::new(vec![Box::new(FakeDecoder)]);
    let exporter = &WritingExporter;
    let store = &FakeStore {
        written: Mutex::new(vec![]),
    };

    let result = cr_app::decompile::DecompileModel {
        registry: &registry,
        exporter,
    }
    .execute(
        &source,
        &RelPath::new("model.mdl").unwrap(),
        store,
        &ExportOptions::default(),
    );

    assert!(result.is_ok());
    let written = store.written.lock().unwrap();
    let paths: Vec<&str> = written.iter().map(|(p, _)| p.as_str()).collect();
    assert!(paths.contains(&"model.qc"));
    assert!(paths.contains(&"model.smd"));
}
