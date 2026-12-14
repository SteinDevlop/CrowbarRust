use cr_domain::path::{PathError, RelPath};

#[test]
fn normalizes_separators_and_rejects_escapes() {
    assert_eq!(
        RelPath::new("models\\props/crate.mdl").unwrap().as_str(),
        "models/props/crate.mdl"
    );
    assert!(matches!(RelPath::new(""), Err(PathError::Empty)));
    assert!(matches!(RelPath::new("../x"), Err(PathError::Traversal(_))));
    assert!(matches!(
        RelPath::new("a/../../x"),
        Err(PathError::Traversal(_))
    ));
    assert!(matches!(
        RelPath::new("/etc/x"),
        Err(PathError::Absolute(_))
    ));
    assert!(matches!(RelPath::new("C:\\x"), Err(PathError::Absolute(_))));
}
