//! cr-export::smod::qc::physics — escritura de QC colisión.

use crate::error::ExportError;
use cr_domain::model::Collision;

/// Escribe comandos QC de colisión para un modelo de colisión.
pub fn write_qc_collision(collision: &Collision) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str("$collisionmodel \"\"\n");

    let total_mass: f32 = collision.solids.iter().map(|s| s.mass).sum();
    out.push_str(&format!("$mass {:.6}\n", total_mass));

    if collision.solids.len() > 1 {
        out.push_str("$collisionjoints\n");
        for (i, solid) in collision.solids.iter().enumerate() {
            out.push_str(&format!(
                "{} {} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
                i,
                solid.bone.map(|b| b.0).unwrap_or(0),
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                solid.mass
            ));
        }
    }

    for line in collision.text.lines() {
        out.push_str(line);
        out.push('\n');
    }

    Ok(out.into_bytes())
}
