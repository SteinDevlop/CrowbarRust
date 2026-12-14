//! cr-gui::screens::check — pantalla de revisión de materiales (F-15).
//!
//! View-model sin `egui`: muestra los hallazgos de `CheckModel` (checksums,
//! materiales y texturas faltantes).

use cr_app::check::Finding;

/// Pantalla de revisión de modelo.
pub struct CheckScreen {
    findings: Vec<Finding>,
}

impl CheckScreen {
    pub fn new() -> Self {
        Self {
            findings: Vec::new(),
        }
    }

    pub fn set_findings(&mut self, findings: Vec<Finding>) {
        self.findings = findings;
    }

    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    pub fn has_findings(&self) -> bool {
        !self.findings.is_empty()
    }

    pub fn formatted_text(&self) -> String {
        if self.findings.is_empty() {
            return "Sin hallazgos.".to_string();
        }
        self.findings
            .iter()
            .map(|f| match f {
                Finding::ChecksumMismatch(companion) => {
                    format!("checksum mismatch: {companion:?}")
                }
                Finding::MissingCompanion(companion) => {
                    format!("missing companion: {companion:?}")
                }
                Finding::MissingMaterial(material) => {
                    format!("missing material: {material}")
                }
                Finding::MissingTexture { material, texture } => {
                    format!("missing texture: {texture} (material {material})")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Dibujo con egui en P5-T05.
    }
}

impl Default for CheckScreen {
    fn default() -> Self {
        Self::new()
    }
}
