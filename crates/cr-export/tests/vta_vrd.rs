use cr_domain::ids::Checksum;
use cr_domain::math::Vec3;
use cr_domain::model::{Flex, FlexVertex, Model};
use cr_export::smod::vrd::write_vrd;
use cr_export::smod::vta::write_vta;

fn test_flex() -> Flex {
    Flex {
        name: "flex0".to_string(),
        body_part: 0,
        vertices: vec![FlexVertex {
            index: 0,
            position_delta: Vec3::new(0.1, 0.0, 0.0),
            normal_delta: Vec3::new(0.0, 0.1, 0.0),
        }],
    }
}

#[test]
fn writes_vta_for_flex() {
    let flex = test_flex();
    let vta = write_vta(&flex).unwrap();
    let text = String::from_utf8(vta).unwrap();
    assert!(text.contains("flex0"));
    assert!(text.contains("0.100000"));
}

#[test]
fn writes_vrd_for_sequence_with_axis_interp() {
    let model = Model {
        name: "test".to_string(),
        version: cr_domain::ids::MdlVersion(44),
        checksum: Checksum(0),
        bones: vec![cr_domain::model::Bone {
            name: "bone0".to_string(),
            parent: None,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            surface_prop: "default".to_string(),
            procedural: None,
        }],
        materials: vec![],
        material_dirs: vec![],
        skin_families: vec![],
        body_parts: vec![],
        animations: vec![],
        sequences: vec![cr_domain::model::Sequence {
            name: "seq0".to_string(),
            activity: "idle".to_string(),
            animations: vec![],
            events: vec![],
            fps: 30.0,
            looping: false,
        }],
        attachments: vec![],
        hitbox_sets: vec![],
        bone_controllers: vec![],
        ik_chains: vec![],
        flexes: vec![test_flex()],
        eyeballs: vec![],
        collision: None,
        static_prop: false,
    };
    let sequence = &model.sequences[0];
    let poses = vec![vec![cr_domain::model::BonePose {
        position: Vec3::new(0.0, 0.0, 0.0),
        rotation: Vec3::new(0.0, 0.0, 0.0),
    }]];
    let vrd = write_vrd(sequence, &poses).unwrap();
    let text = String::from_utf8(vrd).unwrap();
    assert!(text.contains("seq0"));
}
