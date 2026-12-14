//! cr-export::smd::vta — escritura de VTA (v44–49).

use crate::error::ExportError;
use cr_domain::model::Flex;

/// Escribe un archivo VTA (Vertex Animation) para un flex.
pub fn write_vta(flex: &Flex) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str(&format!("{}\n", flex.name));
    out.push_str("1\n");
    out.push_str("1\n");
    for vertex in &flex.vertices {
        out.push_str(&format!(
            "{} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
            vertex.index,
            vertex.position_delta.x,
            vertex.position_delta.y,
            vertex.position_delta.z,
            vertex.normal_delta.x,
            vertex.normal_delta.y,
            vertex.normal_delta.z,
        ));
    }

    Ok(out.into_bytes())
}
