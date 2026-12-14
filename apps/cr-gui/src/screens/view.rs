#![allow(dead_code)]

//! cr-gui::screens::view — pantalla "View" (F-09).

use crate::app_state::{AppState, view_model_impl};
use crate::{card, primary_button, screen_title, secondary_button, text_input};

/// Pantalla de ver modelo.
#[derive(Default)]
pub struct ViewScreen {
    model_path: String,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
}

impl ViewScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "View");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("Modelo");
            ui.separator();

            if let Some(game) = state.selected_game() {
                ui.label(format!("Juego: {}", game.name));
                match &game.model_viewer {
                    Some(v) => ui.label(format!("Visor: {}", v.to_string_lossy())),
                    None => ui.label(egui::RichText::new("Sin visor configurado").weak()),
                };
            } else {
                ui.label(egui::RichText::new("No hay juego seleccionado").weak());
            }

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Archivo MDL:");
                let mut model = self.model_path.clone();
                if text_input(ui, &mut model, "Ruta al archivo .mdl").changed() {
                    self.model_path = model;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new()
                        .add_filter("MDL files", &["mdl"])
                        .pick_file()
                {
                    self.model_path = p.to_string_lossy().to_string();
                }
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Acción");
            ui.separator();

            ui.horizontal(|ui| {
                let can_run = state
                    .selected_game()
                    .map(|g| g.model_viewer.is_some())
                    .unwrap_or(false)
                    && !self.model_path.is_empty()
                    && !self.job_running;
                if can_run
                    && primary_button(ui, "Abrir visor").clicked()
                    && let Some(game) = state.selected_game()
                {
                    self.job_running = true;
                    self.job_done = false;
                    self.job_error = None;
                    let model = self.model_path.clone();
                    let game = game.clone();
                    state.spawn_job("view", move |sink, _cancel| {
                        view_model_impl(&game, &model, sink)
                    });
                }
                if self.job_done && primary_button(ui, "Reopen").clicked() {
                    self.job_done = false;
                    self.job_error = None;
                    if let Some(game) = state.selected_game() {
                        self.job_running = true;
                        let model = self.model_path.clone();
                        let game = game.clone();
                        state.spawn_job("view", move |sink, _cancel| {
                            view_model_impl(&game, &model, sink)
                        });
                    }
                }
                if let Some(e) = &self.job_error {
                    ui.label(
                        egui::RichText::new(e).color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)),
                    );
                }
            });
        });

        if self.job_running {
            let has_running = state.jobs.iter().any(|j| !j.is_terminal());
            if !has_running {
                self.job_running = false;
                if let Some(last) = state.log_messages().last() {
                    if last.contains("Error") || last.contains("error") {
                        self.job_error = Some(last.clone());
                    } else if last.contains("Finalizado") {
                        self.job_done = true;
                    }
                }
            }
        }

        if !state.log_messages().is_empty() {
            ui.separator();
            ui.label("Output Log:");
            for msg in state.log_messages().iter().rev().take(20) {
                ui.label(egui::RichText::new(msg).monospace().size(12.0));
            }
        }
    }
}
