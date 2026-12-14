use cr_domain::ids::{BoneIndex, MdlVersion};
use cr_domain::math::Vec3;
use cr_domain::model::{Bone, Model};
use cr_export::smod::reference_v3::write_reference_smd;

fn test_model() -> Model {
    Model {
        name: "test".to_string(),
        version: MdlVersion(44),
        checksum: cr_domain::ids::Checksum(0),
        bones: vec![
            Bone {
                name: "bone0".to_string(),
                parent: None,
                position: Vec3::new(0.0, 0.0, 0.0),
                rotation: Vec3::new(0.0, 0.0, 0.0),
                surface_prop: "default".to_string(),
                procedural: None,
            },
            Bone {
                name: "bone1".to_string(),
                parent: Some(BoneIndex(0)),
                position: Vec3::new(1.0, 2.0, 3.0),
                rotation: Vec3::new(0.0, 0.0, 0.0),
                surface_prop: "default".to_string(),
                procedural: None,
            },
        ],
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
fn writes_single_triangle() {
    let model = test_model();
    let smd = write_reference_smd(&model).unwrap();
    let text = String::from_utf8(smd).unwrap();
    assert!(text.contains("version 1"));
    assert!(text.contains("nodes"));
    assert!(text.contains("\"bone0\""));
    assert!(text.contains("\"bone1\""));
    assert!(text.contains("skeleton"));
    assert!(text.contains("triangles"));
}

#[test]
fn static_prop_rotates_axes() {
    let mut model = test_model();
    model.static_prop = true;
    let smd = write_reference_smd(&model).unwrap();
    let text = String::from_utf8(smd).unwrap();
    // static_prop rota ejes: posición (y, -x, z)
    assert!(text.contains("2.000000 -1.000000 3.000000"));
}
