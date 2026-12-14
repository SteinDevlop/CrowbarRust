mod support;

use cr_app::package::{PackageEntry, PackageSource};
use cr_app::{ModelSource, RelPath};
use cr_domain::ids::Checksum;
use cr_domain::path::PathError;

use crate::support::MemoryPackage;

#[test]
fn package_source_finds_companions_ignoring_case() {
    let pkg = MemoryPackage::new(vec![
        ("model.mdl".to_string(), b"IDST\x01\x00\x00\x00".to_vec()),
        ("MODEL.VVD".to_string(), b"IDSV\x01\x00\x00\x00".to_vec()),
    ]);
    let source = PackageSource::new(&pkg);
    let result = source.read(&RelPath::new("model.mdl").unwrap()).unwrap();
    assert!(result.is_some());
    let result = source.read(&RelPath::new("model.vvd").unwrap()).unwrap();
    assert!(result.is_some());
}

#[test]
fn lists_only_mdl_sorted() {
    let pkg = MemoryPackage::new(vec![
        ("z.mdl".to_string(), vec![]),
        ("a.txt".to_string(), vec![]),
        ("M.MDL".to_string(), vec![]),
        ("m.mdl".to_string(), vec![]),
    ]);
    let source = PackageSource::new(&pkg);
    let models = source.list_models(true).unwrap();
    let names: Vec<String> = models.iter().map(|p| p.as_str().to_string()).collect();
    assert_eq!(
        names,
        vec![
            "M.MDL".to_string(),
            "m.mdl".to_string(),
            "z.mdl".to_string()
        ]
    );
}

#[test]
fn package_entry_has_path_size_crc() {
    let entry = PackageEntry {
        path: RelPath::new("a/b.mdl").unwrap(),
        size: 42,
        crc32: Checksum(0x7FFFFFFF),
    };
    assert_eq!(entry.path.as_str(), "a/b.mdl");
    assert_eq!(entry.size, 42);
    assert_eq!(entry.crc32.0, 0x7FFFFFFF);
}

#[test]
fn package_reader_contract_rejects_unsafe_path() {
    assert!(matches!(
        RelPath::new("../x.mdl"),
        Err(PathError::Traversal(_))
    ));
    assert!(matches!(
        RelPath::new("/etc/x"),
        Err(PathError::Absolute(_))
    ));
    assert!(matches!(RelPath::new("C:\\x"), Err(PathError::Absolute(_))));
    assert!(matches!(RelPath::new(""), Err(PathError::Empty)));
}
