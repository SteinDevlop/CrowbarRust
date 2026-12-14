#![allow(dead_code)]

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

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Juegos detectados");
        ui.separator();

        if self.games.is_empty() {
            ui.label("No se detectaron juegos.");
        } else {
            for (i, game) in self.games.iter().enumerate() {
                let selected = self.selected == Some(i);
                if ui.selectable_label(selected, &game.name).clicked() {
                    self.selected = Some(i);
                }
                ui.label(format!("  motor: {:?}", game.engine));
                ui.label(format!("  studiomdl: {}", game.studiomdl.display()));
                if let Some(viewer) = &game.model_viewer {
                    ui.label(format!("  visor: {}", viewer.display()));
                }
                ui.separator();
            }
            if let Some(sel) = self.selected_name() {
                ui.label(format!("Seleccionado: {sel}"));
            }
        }

        ui.separator();
        ui.label(format!("Estado del trabajo: {:?}", self.job_state));
        ui.label(format!("Ejecutar habilitado: {}", self.run_enabled()));
    }
}

impl Default for GamesScreen {
    fn default() -> Self {
        Self::new()
    }
}
