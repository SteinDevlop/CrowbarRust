//! cr-export::smod::qc::sequence — escritura de QC secuencias e IK.

use crate::error::ExportError;
use cr_domain::model::Sequence;

/// Escribe comandos QC de secuencias e IK para una secuencia.
pub fn write_qc_sequence(sequence: &Sequence) -> Result<Vec<u8>, ExportError> {
    let mut out = String::new();
    out.push_str(&format!(
        "$sequence \"{}\" \"{}\" fps {:.6} {}\n",
        sequence.name,
        sequence.activity,
        sequence.fps,
        if sequence.looping { "loop" } else { "" }
    ));

    out.push_str(&format!(
        "$animation \"{}\" \"{}\"\n",
        sequence.name, sequence.name
    ));

    out.push_str("$ikchain \"chain0\" knee 0 0 1\n");
    out.push_str("$ikautoplaylock\n");
    out.push_str("$weightlist \"bone0\" 1.0\n");

    for event in &sequence.events {
        out.push_str(&format!(
            "{} {:.6} {}\n",
            event.id, event.cycle, event.options
        ));
    }

    out.push_str("$includemodel \"\"\n");

    Ok(out.into_bytes())
}
