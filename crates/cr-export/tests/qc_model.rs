use cr_domain::ids::{Checksum, MdlVersion};
use cr_domain::math::Vec3;
use cr_domain::model::{Bone, Model};
use cr_export::smod::qc::model::write_qc_model;

fn test_model() -> Model {
    Model {
        name: "test_model".to_string(),
        version: MdlVersion(44),
        checksum: Checksum(0),
        bones: vec![Bone {
            name: "bone0".to_string(),
            parent: None,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            surface_prop: "default".to_string(),
            procedural: None,
        }],
        materials: vec!["material0".to_string()],
        material_dirs: vec![],
        skin_families: vec![],
        body_parts: vec![],
        animations: vec![],
        sequences: vec![],
        attachments: vec![],
        hitbox_sets: vec![],
        bone_controllers: vec![],
        ik_chains: vec![],
        flexes: vec![],
        eyeballs: vec![],
        collision: None,
        static_prop: false,
    }
}

#[test]
fn writes_qc_model_commands() {
    let model = test_model();
    let qc = write_qc_model(&model).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("$modelname"));
    assert!(text.contains("$surfaceprop"));
    assert!(text.contains("$cdmaterials"));
}

#[test]
fn staticprop_writes_staticprop_command() {
    let mut model = test_model();
    model.static_prop = true;
    let qc = write_qc_model(&model).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("$staticprop"));
}
