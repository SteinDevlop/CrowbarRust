//! cr-export::smd::animation — escritura de SMD de animación (v44–49).

use crate::error::ExportError;
use cr_domain::ids::BoneIndex;
use cr_domain::model::Animation;

/// Escribe un SMD de animación para una animación.
pub fn write_animation_smd(animation: &Animation) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str("version 1\n");
    out.push_str("nodes\n");
    let mut bone_indices: Vec<BoneIndex> = Vec::new();
    for frame in &animation.frames {
        for i in 0..frame.len() {
            if !bone_indices.contains(&BoneIndex(i)) {
                bone_indices.push(BoneIndex(i));
            }
        }
    }
    bone_indices.sort_by_key(|b| b.0);
    for (i, bone) in bone_indices.iter().enumerate() {
        let parent = if i == 0 { -1 } else { i as i32 - 1 };
        out.push_str(&format!("  {} \"bone{}\" {}\n", i, bone.0, parent));
    }
    out.push_str("skeleton\n");
    for (frame_idx, frame) in animation.frames.iter().enumerate() {
        out.push_str(&format!("  time {}\n", frame_idx));
        for (bone_idx, pose) in frame.iter().enumerate() {
            out.push_str(&format!(
                "    {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
                bone_idx,
                pose.position.x,
                pose.position.y,
                pose.position.z,
                pose.rotation.x,
                pose.rotation.y,
                pose.rotation.z
            ));
        }
    }

    Ok(out.into_bytes())
}
