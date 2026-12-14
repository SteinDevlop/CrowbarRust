mod support;

use cr_app::unpack::UnpackPackage;

use crate::support::{MemoryPackage, MemorySink, MemoryStore};

#[test]
fn unpack_writes_all_files() {
    let pkg = MemoryPackage::new(vec![
        ("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
        ("model.vvd".to_string(), b"IDSV\x01\x00\x00\x00".to_vec()),
        ("readme.txt".to_string(), b"hello".to_vec()),
    ]);
    let store = MemoryStore::new();
    let sink = MemorySink::new();

    let unpacker = UnpackPackage::new();
    let result = unpacker.execute(
        &pkg,
        None,
        &store,
        &sink,
        &cr_app::ports::CancelToken::default(),
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    assert_eq!(report.written, 3);
    assert_eq!(report.failed.len(), 0);

    // Verificar que los archivos se escribieron
    let written = store.written.lock().unwrap();
    assert!(written.contains_key("model.mdl"));
    assert!(written.contains_key("model.vvd"));
    assert!(written.contains_key("readme.txt"));
    assert_eq!(written.get("readme.txt").unwrap(), b"hello");
}

#[test]
fn unpack_skips_nonexistent_filter() {
    let pkg = MemoryPackage::new(vec![(
        "model.mdl".to_string(),
        b"IDST\x01\x00\x00\x00".to_vec(),
    )]);
    let store = MemoryStore::new();
    let sink = MemorySink::new();

    let unpacker = UnpackPackage::new();
    let result = unpacker.execute(
        &pkg,
        Some("nonexistent"),
        &store,
        &sink,
        &cr_app::ports::CancelToken::default(),
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    assert_eq!(report.written, 0);
    let written = store.written.lock().unwrap();
    assert!(written.is_empty());
}

#[test]
fn unpack_unsafe_path_is_rejected_and_continues() {
    // Paquete con una entrada válida y otra que falla al leer (simula ruta insegura)
    let pkg = MemoryPackage::new(vec![
        ("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
        ("evil.mdl".to_string(), b"evil".to_vec()),
    ])
    .with_fail_on_path("evil.mdl");
    let store = MemoryStore::new();
    let sink = MemorySink::new();

    let unpacker = UnpackPackage::new();
    let result = unpacker.execute(
        &pkg,
        None,
        &store,
        &sink,
        &cr_app::ports::CancelToken::default(),
    );

    assert!(result.is_ok());
    let report = result.unwrap();
    assert_eq!(report.written, 1);
    assert_eq!(report.failed.len(), 1);
    let written = store.written.lock().unwrap();
    assert!(!written.contains_key("evil.mdl"));
    assert!(written.contains_key("model.mdl"));
}
