use std::collections::HashMap;
use std::path::PathBuf;

use cr_app::check::{
    CheckModel, Finding, MaterialRefs, ModelChecksums, ModelMaterials, VmtInfo, VmtParser,
};
use cr_app::game_files::{FileLocation, GameFiles};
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

struct NoChecksums;

impl ModelChecksums for NoChecksums {
    fn checksums(&self, _files: &ModelFiles) -> Result<Vec<(Companion, i32)>, DecodeError> {
        Ok(vec![])
    }
}

struct FakeMaterials {
    refs: MaterialRefs,
}

impl ModelMaterials for FakeMaterials {
    fn materials(&self, _mdl: &[u8]) -> Result<MaterialRefs, DecodeError> {
        Ok(self.refs.clone())
    }
}

struct SimpleVmt;

impl VmtParser for SimpleVmt {
    fn parse(&self, source: &str) -> VmtInfo {
        let mut info = VmtInfo::default();
        for line in source.lines() {
            let line = line.trim();
            if let Some((key, value)) = line.split_once(' ') {
                let value = value.trim().trim_matches('"').to_string();
                match key.trim_matches('"').to_ascii_lowercase().as_str() {
                    "$basetexture" => info.basetexture = Some(value),
                    "$bumpmap" => info.bumpmap = Some(value),
                    "include" => info.include = Some(value),
                    _ => {}
                }
            }
        }
        info
    }
}

struct FakeGame {
    files: HashMap<String, Vec<u8>>,
}

impl GameFiles for FakeGame {
    fn find_all(&self, path: &RelPath) -> Result<Vec<FileLocation>, StoreError> {
        if self.files.contains_key(path.as_str()) {
            Ok(vec![FileLocation {
                search_path: PathBuf::from("game"),
                in_package: None,
                priority: 0,
            }])
        } else {
            Ok(vec![])
        }
    }

    fn read(&self, _location: &FileLocation, path: &RelPath) -> Result<Vec<u8>, StoreError> {
        self.files
            .get(path.as_str())
            .cloned()
            .ok_or_else(|| StoreError {
                path: path.as_str().to_string(),
                message: "not found".to_string(),
            })
    }
}

fn game(files: &[(&str, &str)]) -> FakeGame {
    FakeGame {
        files: files
            .iter()
            .map(|(path, content)| (path.to_string(), content.as_bytes().to_vec()))
            .collect(),
    }
}

#[test]
fn missing_material_searches_every_material_dir() {
    let source = FakeSource {
        mdl: b"IDST".to_vec(),
    };
    let materials = FakeMaterials {
        refs: MaterialRefs {
            dirs: vec!["models/a/".to_string(), "models/b/".to_string()],
            materials: vec!["wood".to_string()],
        },
    };
    // El VMT existe en la segunda carpeta.
    let game = game(&[(
        "materials/models/b/wood.vmt",
        "$basetexture \"models/b/wood\"",
    )]);
    let check = CheckModel {
        checksums: &NoChecksums,
        materials: Some(&materials),
        vmt: Some(&SimpleVmt),
        game: Some(&game),
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    // No faltan materiales, pero el VTF referenciado sí existe? No está, falta.
    assert_eq!(
        findings,
        vec![Finding::MissingTexture {
            material: "materials/models/b/wood.vmt".to_string(),
            texture: "materials/models/b/wood.vtf".to_string(),
        }]
    );
}

#[test]
fn missing_material_when_not_in_any_dir() {
    let source = FakeSource {
        mdl: b"IDST".to_vec(),
    };
    let materials = FakeMaterials {
        refs: MaterialRefs {
            dirs: vec!["models/a/".to_string(), "models/b/".to_string()],
            materials: vec!["ghost".to_string()],
        },
    };
    let game = game(&[]);
    let check = CheckModel {
        checksums: &NoChecksums,
        materials: Some(&materials),
        vmt: Some(&SimpleVmt),
        game: Some(&game),
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    assert_eq!(
        findings,
        vec![Finding::MissingMaterial(
            "materials/models/a/ghost.vmt".to_string()
        )]
    );
}

#[test]
fn missing_texture_names_its_material() {
    let source = FakeSource {
        mdl: b"IDST".to_vec(),
    };
    let materials = FakeMaterials {
        refs: MaterialRefs {
            dirs: vec!["models/a/".to_string()],
            materials: vec!["wood".to_string()],
        },
    };
    let game = game(&[(
        "materials/models/a/wood.vmt",
        "$basetexture \"models/a/wood\"",
    )]);
    let check = CheckModel {
        checksums: &NoChecksums,
        materials: Some(&materials),
        vmt: Some(&SimpleVmt),
        game: Some(&game),
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    assert_eq!(
        findings,
        vec![Finding::MissingTexture {
            material: "materials/models/a/wood.vmt".to_string(),
            texture: "materials/models/a/wood.vtf".to_string(),
        }]
    );
}

#[test]
fn present_texture_produces_no_findings() {
    let source = FakeSource {
        mdl: b"IDST".to_vec(),
    };
    let materials = FakeMaterials {
        refs: MaterialRefs {
            dirs: vec!["models/a/".to_string()],
            materials: vec!["wood".to_string()],
        },
    };
    let game = game(&[
        (
            "materials/models/a/wood.vmt",
            "$basetexture \"models/a/wood\"",
        ),
        ("materials/models/a/wood.vtf", "vtf"),
    ]);
    let check = CheckModel {
        checksums: &NoChecksums,
        materials: Some(&materials),
        vmt: Some(&SimpleVmt),
        game: Some(&game),
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    assert!(findings.is_empty());
}

#[test]
fn include_cycle_terminates() {
    let source = FakeSource {
        mdl: b"IDST".to_vec(),
    };
    let materials = FakeMaterials {
        refs: MaterialRefs {
            dirs: vec![],
            materials: vec!["a".to_string()],
        },
    };
    let game = game(&[
        ("materials/a.vmt", "$basetexture \"t\"\ninclude \"b.vmt\""),
        ("materials/b.vmt", "$basetexture \"t\"\ninclude \"a.vmt\""),
        ("materials/t.vtf", "vtf"),
    ]);
    let check = CheckModel {
        checksums: &NoChecksums,
        materials: Some(&materials),
        vmt: Some(&SimpleVmt),
        game: Some(&game),
    };

    let findings = check
        .execute(&source, &RelPath::new("model.mdl").unwrap())
        .unwrap();
    assert!(findings.is_empty());
}
