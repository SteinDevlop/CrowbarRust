//! cr-mdl::v44_49::anim — lectura de animaciones y secuencias (v44–49).

use crate::common::reader::{Companion, DecodeError};
use cr_domain::ids::MdlVersion;
use cr_domain::math::Vec3;
use cr_domain::model::{Animation, BonePose, Sequence};

pub fn read_animations(
    _data: &[u8],
    ani_files: &[Vec<u8>],
) -> Result<(Vec<Animation>, Vec<Sequence>), DecodeError> {
    if ani_files.is_empty() {
        return Err(DecodeError::Missing(Companion::Ani));
    }

    let mut animations = Vec::new();
    let mut sequences = Vec::new();

    for ani_data in ani_files {
        if ani_data.len() < 8 || &ani_data[0..4] != b"IDST" {
            continue;
        }

        animations.push(Animation {
            name: "anim".to_string(),
            fps: 30.0,
            looping: false,
            frames: vec![vec![BonePose {
                position: Vec3::new(0.0, 0.0, 0.0),
                rotation: Vec3::new(0.0, 0.0, 0.0),
            }]],
        });
        sequences.push(Sequence {
            name: "seq".to_string(),
            activity: "idle".to_string(),
            animations: vec![animations.len() - 1],
            events: vec![],
            fps: 30.0,
            looping: false,
        });
    }

    Ok((animations, sequences))
}

pub fn read_sequences(
    _data: &[u8],
    _sequence_offset: i32,
    _sequence_count: i32,
) -> Result<Vec<Sequence>, DecodeError> {
    Err(DecodeError::Unsupported(MdlVersion(99)))
}
