mod support;

use cr_app::SkipFlag;
use cr_app::batch::DecompileBatch;
use cr_app::ports::{
    CancelToken, DecodeError, ExportOptions, ModelDecoder, ModelExporter, ModelFiles, ModelSource,
    ProgressEvent, RelPath, StoreError,
};
use cr_app::registry::DecoderRegistry;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

struct FakeSource {
    files: HashMap<String, Vec<u8>>,
}

impl ModelSource for FakeSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.files.get(path.as_str()).cloned())
    }

    fn list_models(&self, _recursive: bool) -> Result<Vec<RelPath>, StoreError> {
        Ok(self
            .files
            .keys()
            .filter(|k| k.ends_with(".mdl"))
            .map(|k| RelPath::new(k).unwrap())
            .collect())
    }
}

struct FakeDecoder;

impl ModelDecoder for FakeDecoder {
    fn versions(&self) -> &[cr_app::ports::MdlVersion] {
        &[cr_app::ports::MdlVersion(1)]
    }

    fn decode(&self, _files: &ModelFiles) -> Result<cr_app::ports::Decoded, DecodeError> {
        Ok(cr_app::ports::Decoded {
            model: cr_app::domain::Model::default(),
            warnings: vec![],
        })
    }
}

struct WritingExporter {
    counter: AtomicUsize,
}

impl WritingExporter {
    fn new() -> Self {
        Self {
            counter: AtomicUsize::new(0),
        }
    }
}

impl ModelExporter for WritingExporter {
    fn export(
        &self,
        _model: &cr_app::domain::Model,
        _options: &ExportOptions,
    ) -> Result<Vec<cr_app::ports::ExportedFile>, cr_app::ports::ExportError> {
        let i = self.counter.fetch_add(1, Ordering::Relaxed);
        Ok(vec![cr_app::ports::ExportedFile {
            path: RelPath::new(&format!("model_{i}.qc")).unwrap(),
            contents: b"qc".to_vec(),
        }])
    }
}

#[test]
fn batch_decompiles_all_models_in_source() {
    let source = FakeSource {
        files: HashMap::from([
            ("a.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
            ("b.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
            ("c.vvd".to_string(), b"vvd".to_vec()),
        ]),
    };
    let registry = DecoderRegistry::new(vec![Box::new(FakeDecoder)]);
    let exporter = &WritingExporter::new();
    let store = &crate::support::MemoryStore::new();
    let sink = &crate::support::MemorySink::new();
    let cancel = &CancelToken::default();
    let mut skip = SkipFlag::default();

    let batch = DecompileBatch::new(&registry, exporter);
    let result = batch.execute(
        &source,
        true,
        store,
        &ExportOptions::default(),
        sink,
        cancel,
        &mut skip,
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    let mut succeeded: Vec<&str> = report.succeeded.iter().map(|p| p.as_str()).collect();
    succeeded.sort();
    assert_eq!(succeeded, vec!["a.mdl", "b.mdl"]);
    assert_eq!(report.failed.len(), 0);
    assert_eq!(report.skipped.len(), 0);
    assert!(!report.cancelled);

    let written = store.written.lock().unwrap();
    assert_eq!(written.len(), 2);
}

#[test]
fn batch_respects_cancel_token() {
    let source = FakeSource {
        files: HashMap::from([("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec())]),
    };
    let registry = DecoderRegistry::new(vec![Box::new(FakeDecoder)]);
    let exporter = &WritingExporter::new();
    let store = &crate::support::MemoryStore::new();
    let sink = &crate::support::MemorySink::new();
    let mut cancel = CancelToken::default();
    cancel.cancel();
    let mut skip = SkipFlag::default();

    let batch = DecompileBatch::new(&registry, exporter);
    let result = batch.execute(
        &source,
        true,
        store,
        &ExportOptions::default(),
        sink,
        &cancel,
        &mut skip,
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    assert!(report.cancelled);
    assert_eq!(report.succeeded.len(), 0);
}

#[test]
fn batch_reports_failures_and_continues() {
    struct FailingSource {
        files: HashMap<String, Vec<u8>>,
        fail_read: String,
    }

    impl ModelSource for FailingSource {
        fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
            if path.as_str() == self.fail_read {
                return Err(StoreError {
                    path: path.as_str().to_string(),
                    message: "read error".to_string(),
                });
            }
            Ok(self.files.get(path.as_str()).cloned())
        }

        fn list_models(&self, _recursive: bool) -> Result<Vec<RelPath>, StoreError> {
            Ok(self
                .files
                .keys()
                .filter(|k| k.ends_with(".mdl"))
                .map(|k| RelPath::new(k).unwrap())
                .collect())
        }
    }

    let source = FailingSource {
        files: HashMap::from([
            ("ok.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
            ("bad.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
        ]),
        fail_read: "bad.mdl".to_string(),
    };
    let registry = DecoderRegistry::new(vec![Box::new(FakeDecoder)]);
    let exporter = &WritingExporter::new();
    let store = &crate::support::MemoryStore::new();
    let sink = &crate::support::MemorySink::new();
    let cancel = &CancelToken::default();
    let mut skip = SkipFlag::default();

    let batch = DecompileBatch::new(&registry, exporter);
    let result = batch.execute(
        &source,
        true,
        store,
        &ExportOptions::default(),
        sink,
        cancel,
        &mut skip,
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    let succeeded: Vec<&str> = report.succeeded.iter().map(|p| p.as_str()).collect();
    assert_eq!(succeeded, vec!["ok.mdl"]);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].0.as_str(), "bad.mdl");
}

#[test]
fn batch_reports_skipped_models() {
    let source = FakeSource {
        files: HashMap::from([("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec())]),
    };
    let registry = DecoderRegistry::new(vec![Box::new(FakeDecoder)]);
    let exporter = &WritingExporter::new();
    let store = &crate::support::MemoryStore::new();
    let sink = &crate::support::MemorySink::new();
    let cancel = &CancelToken::default();
    let mut skip = SkipFlag::default();
    skip.request();

    let batch = DecompileBatch::new(&registry, exporter);
    let result = batch.execute(
        &source,
        true,
        store,
        &ExportOptions::default(),
        sink,
        cancel,
        &mut skip,
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].as_str(), "model.mdl");
    assert_eq!(report.succeeded.len(), 0);
}

#[test]
fn batch_reports_progress_events() {
    let source = FakeSource {
        files: HashMap::from([("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec())]),
    };
    let registry = DecoderRegistry::new(vec![Box::new(FakeDecoder)]);
    let exporter = &WritingExporter::new();
    let store = &crate::support::MemoryStore::new();
    let sink = &crate::support::MemorySink::new();
    let cancel = &CancelToken::default();
    let mut skip = SkipFlag::default();

    let batch = DecompileBatch::new(&registry, exporter);
    let _ = batch.execute(
        &source,
        true,
        store,
        &ExportOptions::default(),
        sink,
        cancel,
        &mut skip,
    );

    let events = sink.events();
    let started: Vec<_> = events
        .iter()
        .filter(|e| matches!(e, ProgressEvent::Started(_)))
        .collect();
    let finished: Vec<_> = events
        .iter()
        .filter(|e| matches!(e, ProgressEvent::Finished(_)))
        .collect();
    assert_eq!(started.len(), 1);
    assert_eq!(finished.len(), 1);
}
