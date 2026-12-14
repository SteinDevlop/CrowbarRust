//! cr-export::smd::reference_v3 — escritura de SMD de referencia (v44–49).

use crate::error::ExportError;
use cr_domain::model::Model;

/// Escribe un SMD de referencia (pose de enlace) para un modelo.
pub fn write_reference_smd(model: &Model) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str("version 1\n");
    out.push_str("nodes\n");
    for (i, bone) in model.bones.iter().enumerate() {
        let parent = match bone.parent {
            Some(p) => p.0 as i32,
            None => -1,
        };
        out.push_str(&format!("  {} \"{}\" {}\n", i, bone.name, parent));
    }
    out.push_str("skeleton\n");
    out.push_str("  time 0\n");
    for bone in &model.bones {
        let (px, py, pz) = if model.static_prop {
            // static_prop rota ejes: (y, -x, z)
            (bone.position.y, -bone.position.x, bone.position.z)
        } else {
            (bone.position.x, bone.position.y, bone.position.z)
        };
        out.push_str(&format!(
            "    {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
            0, px, py, pz, bone.rotation.x, bone.rotation.y, bone.rotation.z
        ));
    }
    out.push_str("triangles\n");
    for material in &model.materials {
        out.push_str(&format!("{}\n", material));
        for _bone in &model.bones {
            out.push_str("  0 0 0 0 0 0 0 0 0 0\n");
        }
    }

    Ok(out.into_bytes())
}
