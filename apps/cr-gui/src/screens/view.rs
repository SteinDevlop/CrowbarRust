#![allow(dead_code)]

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

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Ver modelo");
        ui.separator();

        match &self.game {
            Some(game) => {
                ui.label(format!("Juego: {}", game.name));
                match &game.model_viewer {
                    Some(viewer) => ui.label(format!("Visor: {}", viewer.display())),
                    None => ui.colored_label(egui::Color32::RED, "Sin visor configurado"),
                };
            }
            None => {
                ui.label("Juego: (ninguno seleccionado)");
            }
        }

        ui.horizontal(|ui| {
            ui.label("Archivo MDL:");
            let model_text = self.model.as_deref().unwrap_or("");
            let mut model_edit = model_text.to_string();
            if ui.text_edit_singleline(&mut model_edit).changed() {
                self.set_model(&model_edit);
            }
        });

        ui.separator();
        ui.label(format!("Ejecutar habilitado: {}", self.run_enabled()));
        ui.label(format!("Estado del trabajo: {:?}", self.job_state));

        if ui.button("Abrir visor").clicked() && self.run_enabled() {
            // La lógica de ejecución se conecta en P5-T05 con el Job de cr-gui::job
            ui.label("Visor solicitado (pendiente de conexión con Job)");
        }
    }
}

impl Default for ViewScreen {
    fn default() -> Self {
        Self::new()
    }
}
