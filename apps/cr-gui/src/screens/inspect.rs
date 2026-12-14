#![allow(dead_code)]

//! cr-gui::screens::inspect — pantalla de inspector MDL (F-18).
//!
//! View-model sin `egui`: muestra el resumen de un modelo (nombre, versión,
//! checksum, huesos, materiales, body parts, secuencias, triángulos por LOD).

use cr_app::inspect::ModelSummary;

/// Pantalla de inspector de modelos.
pub struct InspectScreen {
    summary: Option<ModelSummary>,
}

impl InspectScreen {
    pub fn new() -> Self {
        Self { summary: None }
    }

    pub fn set_summary(&mut self, summary: ModelSummary) {
        self.summary = Some(summary);
    }

    pub fn summary(&self) -> Option<&ModelSummary> {
        self.summary.as_ref()
    }

    /// Devuelve el resumen formateado como texto para mostrar en la GUI.
    pub fn formatted_text(&self) -> String {
        match &self.summary {
            Some(s) => format!(
                "MDL: {}\nversion: {}\nchecksum: {}\nbones: {}\nmaterials: {}\nbody_parts: {}\nsequences: {}\ntriangles_per_lod: {}",
                s.name,
                s.version,
                s.checksum,
                s.bones,
                s.materials,
                s.body_parts,
                s.sequences,
                s.triangles_per_lod
                    .iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            None => String::new(),
        }
    }

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Inspector MDL");
        ui.separator();

        match &self.summary {
            Some(s) => {
                ui.label(format!("MDL: {}", s.name));
                ui.label(format!("Versión: {}", s.version));
                ui.label(format!("Checksum: {}", s.checksum));
                ui.label(format!("Huesos: {}", s.bones));
                ui.label(format!("Materiales: {}", s.materials));
                ui.label(format!("Body parts: {}", s.body_parts));
                ui.label(format!("Secuencias: {}", s.sequences));
                ui.label(format!(
                    "Triángulos por LOD: {}",
                    s.triangles_per_lod
                        .iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            None => {
                ui.label("No hay modelo cargado.");
            }
        }
    }
}

impl Default for InspectScreen {
    fn default() -> Self {
        Self::new()
    }
}
