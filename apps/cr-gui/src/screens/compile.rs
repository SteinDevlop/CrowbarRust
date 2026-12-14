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

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Dibujo con egui en P5-T05.
    }
}

impl Default for CompileScreen {
    fn default() -> Self {
        Self::new()
    }
}
