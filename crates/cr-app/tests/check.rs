use cr_app::check::{CheckModel, Finding, ModelChecksums};
use cr_app::ports::{Companion, DecodeError, ModelFiles, ModelSource, RelPath, StoreError};

struct FakeSource {
    mdl: Vec<u8>,
}

impl ModelSource for FakeSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
        if path.as_str() == "model.mdl" {
            Ok(Some(self.mdl.clone()))
        } else {
            Ok(None)
        }
    }

    fn list_models(&self, _recursive: bool) -> Result<Vec<RelPath>, StoreError> {
        Ok(vec![RelPath::new("model.mdl").unwrap()])
    }
}

struct FakeChecksums {
    values: Vec<(Companion, i32)>,
}

impl ModelChecksums for FakeChecksums {
    fn checksums(&self, _files: &ModelFiles) -> Result<Vec<(Companion, i32)>, DecodeError> {
        Ok(self.values.clone())
    }
}

#[test]
fn no_findings_when_checksums_match() {
    let source = FakeSource {
        mdl: b"IDST\x01\x00\x00\x00".to_vec(),
    };
    let checksums = FakeChecksums {
        values: vec![(Companion::Mdl, 100), (Companion::Vvd, 100)],
    };
    let check = CheckModel {
        checksums: &checksums,
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    assert!(findings.is_empty());
}

#[test]
fn reports_all_checksum_mismatches() {
    let source = FakeSource {
        mdl: b"IDST\x01\x00\x00\x00".to_vec(),
    };
    let checksums = FakeChecksums {
        values: vec![
            (Companion::Mdl, 100),
            (Companion::Vvd, 200),
            (Companion::Vtx, 300),
        ],
    };
    let check = CheckModel {
        checksums: &checksums,
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    assert_eq!(
        findings,
        vec![
            Finding::ChecksumMismatch(Companion::Vvd),
            Finding::ChecksumMismatch(Companion::Vtx),
        ]
    );
}

#[test]
fn missing_model_is_not_found() {
    let source = FakeSource {
        mdl: b"IDST\x01\x00\x00\x00".to_vec(),
    };
    let checksums = FakeChecksums { values: vec![] };
    let check = CheckModel {
        checksums: &checksums,
    };

    let result = check.execute(&source, &RelPath::new("absent.mdl").unwrap());
    assert!(result.is_err());
}
