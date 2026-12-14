use cr_domain::ids::BoneIndex;
use cr_domain::math::Vec3;
use cr_domain::model::{Animation, BonePose, Collision, Solid};
use cr_export::smod::animation::write_animation_smd;
use cr_export::smod::physics::write_collision_smd;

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
        text: "".to_string(),
    }
}

fn test_animation() -> Animation {
    Animation {
        name: "idle".to_string(),
        fps: 30.0,
        looping: true,
        frames: vec![vec![BonePose {
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
        }]],
    }
}

#[test]
fn writes_collision_smd() {
    let collision = test_collision();
    let smd = write_collision_smd(&collision).unwrap();
    let text = String::from_utf8(smd).unwrap();
    assert!(text.contains("version 1"));
    assert!(text.contains("triangles"));
    assert!(text.contains("phy"));
}

#[test]
fn writes_animation_smd() {
    let animation = test_animation();
    let smd = write_animation_smd(&animation).unwrap();
    let text = String::from_utf8(smd).unwrap();
    assert!(text.contains("version 1"));
    assert!(text.contains("nodes"));
    assert!(text.contains("skeleton"));
    assert!(text.contains("time 0"));
}

#[test]
fn collision_smd_uses_phy_material() {
    let collision = test_collision();
    let smd = write_collision_smd(&collision).unwrap();
    let text = String::from_utf8(smd).unwrap();
    assert!(text.contains("  phy"));
}

#[test]
fn animation_smd_writes_every_frame() {
    let mut animation = test_animation();
    animation.frames = vec![
        vec![BonePose {
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
        }],
        vec![BonePose {
            position: Vec3::new(1.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
        }],
    ];
    let smd = write_animation_smd(&animation).unwrap();
    let text = String::from_utf8(smd).unwrap();
    assert!(text.contains("time 0"));
    assert!(text.contains("time 1"));
}
