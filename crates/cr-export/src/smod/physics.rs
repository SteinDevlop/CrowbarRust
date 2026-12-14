//! cr-export::smd::physics — escritura de SMD de colisión (v44–49).

use crate::error::ExportError;
use cr_domain::ids::BoneIndex;
use cr_domain::model::Collision;

/// Escribe un SMD de colisión para un modelo de colisión.
pub fn write_collision_smd(collision: &Collision) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str("version 1\n");
    out.push_str("nodes\n");
    let mut bone_indices: Vec<BoneIndex> = Vec::new();
    for solid in &collision.solids {
        if let Some(bone) = solid.bone
            && !bone_indices.contains(&bone)
        {
            bone_indices.push(bone);
        }
    }
    bone_indices.sort_by_key(|b| b.0);
    for (i, bone) in bone_indices.iter().enumerate() {
        out.push_str(&format!("  {} \"bone{}\" {}\n", i, bone.0, -1));
    }
    out.push_str("skeleton\n");
    out.push_str("  time 0\n");
    for bone in &bone_indices {
        out.push_str(&format!(
            "    {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
            bone.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
        ));
    }
    out.push_str("triangles\n");
    out.push_str("  phy\n");
    for solid in &collision.solids {
        for hull in &solid.hulls {
            for triangle in hull {
                let bone = match solid.bone {
                    Some(b) => b.0,
                    None => 0,
                };
                out.push_str(&format!(
                    "  {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {} {:.6} {:.6} {:.6}\n",
                    bone,
                    triangle[0].x,
                    triangle[0].y,
                    triangle[0].z,
                    triangle[1].x,
                    triangle[1].y,
                    triangle[1].z,
                    bone,
                    triangle[2].x,
                    triangle[2].y,
                    triangle[2].z,
                ));
            }
        }
    }

    Ok(out.into_bytes())
}
