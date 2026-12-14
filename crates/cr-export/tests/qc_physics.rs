use cr_domain::ids::BoneIndex;
use cr_domain::math::Vec3;
use cr_domain::model::{Collision, Solid};
use cr_export::smod::qc::physics::write_qc_collision;

fn test_collision() -> Collision {
    Collision {
        solids: vec![Solid {
            bone: Some(BoneIndex(0)),
            mass: 10.0,
            hulls: vec![vec![[
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ]]],
        }],
        text: "limit 1000\n".to_string(),
    }
}

#[test]
fn writes_qc_collision_commands() {
    let collision = test_collision();
    let qc = write_qc_collision(&collision).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("$collisionmodel"));
    assert!(text.contains("$mass"));
}

#[test]
fn multiple_solids_use_collisionjoints() {
    let mut collision = test_collision();
    collision.solids.push(Solid {
        bone: Some(BoneIndex(1)),
        mass: 20.0,
        hulls: vec![],
    });
    let qc = write_qc_collision(&collision).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("$collisionjoints"));
}
