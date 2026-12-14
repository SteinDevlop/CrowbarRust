#![allow(dead_code)]

//! cr-gui::screens::compile — pantalla de compilación (F-08).
//!
//! View-model sin `egui`: requiere un juego con `studiomdl` y un archivo QC.
//! Ejecuta la compilación en un trabajo de segundo plano.

use crate::job::JobState;
use cr_app::tools::GameSetup;

/// Pantalla de compilar un modelo con studiomdl.
pub struct CompileScreen {
    game: Option<GameSetup>,
    qc: Option<String>,
    job_state: JobState,
}

impl CompileScreen {
    pub fn new() -> Self {
        Self {
            game: None,
            qc: None,
            job_state: JobState::Done,
        }
    }

    pub fn set_game(&mut self, game: Option<GameSetup>) {
        self.game = game;
    }

    pub fn set_qc(&mut self, path: &str) {
        self.qc = Some(path.to_string());
    }

    pub fn game(&self) -> Option<&GameSetup> {
        self.game.as_ref()
    }

    pub fn qc(&self) -> Option<&str> {
        self.qc.as_deref()
    }

    pub fn run_enabled(&self) -> bool {
        self.game.is_some() && self.qc.is_some() && !matches!(self.job_state, JobState::Running)
    }

    pub fn job_state(&self) -> &JobState {
        &self.job_state
    }

    pub fn set_job_state(&mut self, state: JobState) {
        self.job_state = state;
    }

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Compilar modelo");
        ui.separator();

        match &self.game {
            Some(game) => {
                ui.label(format!("Juego: {}", game.name));
                ui.label(format!("studiomdl: {}", game.studiomdl.display()));
            }
            None => {
                ui.label("Juego: (ninguno seleccionado)");
            }
        }

        ui.horizontal(|ui| {
            ui.label("Archivo QC:");
            let qc_text = self.qc.as_deref().unwrap_or("");
            let mut qc_edit = qc_text.to_string();
            if ui.text_edit_singleline(&mut qc_edit).changed() {
                self.set_qc(&qc_edit);
            }
        });

        ui.separator();
        ui.label(format!("Ejecutar habilitado: {}", self.run_enabled()));
        ui.label(format!("Estado del trabajo: {:?}", self.job_state));

        if ui.button("Compilar").clicked() && self.run_enabled() {
            // La lógica de ejecución se conecta en P5-T05 con el Job de cr-gui::job
            ui.label("Compilación solicitada (pendiente de conexión con Job)");
        }
    }
}

impl Default for CompileScreen {
    fn default() -> Self {
        Self::new()
    }
}
