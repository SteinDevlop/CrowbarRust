//! cr-gui::screens::games — pantalla de juegos detectados (F-09).
//!
//! View-model sin `egui`: lista los juegos detectados por `cr_game::setup`
//! y permite seleccionar uno como activo.

use crate::job::JobState;
use cr_app::tools::GameSetup;

/// Pantalla de selección de juegos.
pub struct GamesScreen {
    games: Vec<GameSetup>,
    selected: Option<usize>,
    job_state: JobState,
}

impl GamesScreen {
    pub fn new() -> Self {
        Self {
            games: Vec::new(),
            selected: None,
            job_state: JobState::Done,
        }
    }

    pub fn set_games(&mut self, games: Vec<GameSetup>) {
        self.games = games;
        self.selected = if self.games.is_empty() { None } else { Some(0) };
    }

    pub fn games(&self) -> &[GameSetup] {
        &self.games
    }

    pub fn select(&mut self, index: usize) {
        if index < self.games.len() {
            self.selected = Some(index);
        }
    }

    pub fn selected_name(&self) -> Option<&str> {
        self.selected
            .and_then(|i| self.games.get(i))
            .map(|g| g.name.as_str())
    }

    pub fn selected_game(&self) -> Option<&GameSetup> {
        self.selected.and_then(|i| self.games.get(i))
    }

    pub fn job_state(&self) -> &JobState {
        &self.job_state
    }

    pub fn set_job_state(&mut self, state: JobState) {
        self.job_state = state;
    }

    pub fn run_enabled(&self) -> bool {
        self.selected.is_some() && !matches!(self.job_state, JobState::Running)
    }

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Dibujo con egui en P5-T05.
    }
}

impl Default for GamesScreen {
    fn default() -> Self {
        Self::new()
    }
}
