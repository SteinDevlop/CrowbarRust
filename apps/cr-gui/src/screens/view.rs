//! cr-gui::screens::view — pantalla de ver modelo (F-09).
//!
//! View-model sin `egui`: requiere un juego con `model_viewer` y un archivo MDL.

use crate::job::JobState;
use cr_app::tools::GameSetup;

/// Pantalla de abrir un modelo en el visor del juego.
pub struct ViewScreen {
    game: Option<GameSetup>,
    model: Option<String>,
    job_state: JobState,
}

impl ViewScreen {
    pub fn new() -> Self {
        Self {
            game: None,
            model: None,
            job_state: JobState::Done,
        }
    }

    pub fn set_game(&mut self, game: Option<GameSetup>) {
        self.game = game;
    }

    pub fn set_model(&mut self, path: &str) {
        self.model = Some(path.to_string());
    }

    pub fn game(&self) -> Option<&GameSetup> {
        self.game.as_ref()
    }

    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    pub fn run_enabled(&self) -> bool {
        self.game.as_ref().is_some_and(|g| g.model_viewer.is_some())
            && self.model.is_some()
            && !matches!(self.job_state, JobState::Running)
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

impl Default for ViewScreen {
    fn default() -> Self {
        Self::new()
    }
}
