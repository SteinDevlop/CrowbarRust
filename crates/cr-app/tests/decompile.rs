use cr_app::decompile::DecompileError;
use cr_app::domain::Model;
use cr_app::ports::{
    CancelToken, DecodeError, ExportError, ExportOptions, ExportedFile, ModelExporter, ModelSource,
    ProgressSink, RelPath, StoreError,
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
