//! cr-export::smod::qc::model — escritura de QC modelo y geometría.

use crate::error::ExportError;
use cr_domain::model::Model;

/// Escribe comandos QC de modelo y geometría para un modelo descompilado.
pub fn write_qc_model(model: &Model) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str(&format!("$modelname \"{}\"\n", model.name));

    if model.static_prop {
        out.push_str("$staticprop\n");
    }

    out.push_str("$bodygroup \"\"\n");
    out.push_str("studio \"\"\n");

    let surface_prop = model
        .bones
        .first()
        .map(|b| b.surface_prop.as_str())
        .unwrap_or("default");
    out.push_str(&format!("$surfaceprop \"{}\"\n", surface_prop));
    out.push_str("$contents \"0\"\n");
    out.push_str("$eyeposition 0.000000 0.000000 0.000000\n");
    out.push_str("$illumposition 0.000000 0.000000 0.000000\n");
    out.push_str("$cdmaterials \"materials/\"\n");
    out.push_str("$texturegroup \"skinfamilies\"\n");
    out.push_str("{ \"\" }\n");

    for attachment in &model.attachments {
        out.push_str(&format!(
            "$attachment \"{}\" {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
            attachment.name,
            attachment.bone.0,
            attachment.position.x,
            attachment.position.y,
            attachment.position.z,
            attachment.rotation.x,
            attachment.rotation.y,
            attachment.rotation.z
        ));
    }

    for hitbox_set in &model.hitbox_sets {
        out.push_str(&format!("$hboxset \"{}\"\n", hitbox_set.name));
        for hitbox in &hitbox_set.boxes {
            out.push_str(&format!(
                "$hbox {} {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
                hitbox.bone.0,
                hitbox.group,
                hitbox.min.x,
                hitbox.min.y,
                hitbox.min.z,
                hitbox.max.x,
                hitbox.max.y,
                hitbox.max.z
            ));
        }
    }

    for controller in &model.bone_controllers {
        out.push_str(&format!(
            "$controller {} {} {:.6} {:.6}\n",
            controller.bone.0, controller.motion, controller.start, controller.end
        ));
    }

    Ok(out.into_bytes())
}
