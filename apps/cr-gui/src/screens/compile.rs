#![allow(dead_code)]

//! cr-gui::screens::compile — pantalla "Compile" (F-08).

use crate::app_state::{AppState, compile_model_impl};
use crate::{card, primary_button, screen_title, secondary_button, text_input};

/// Pantalla de compilación.
#[derive(Default)]
pub struct CompileScreen {
    qc_path: String,
    output_path: String,
    extra_opts: String,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
    last_job_name: Option<String>,
}

impl CompileScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Compile");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("Paths");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("QC input:");
                let mut qc = self.qc_path.clone();
                if text_input(ui, &mut qc, "Ruta al archivo .qc").changed() {
                    self.qc_path = qc;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new()
                        .add_filter("QC files", &["qc"])
                        .pick_file()
                {
                    self.qc_path = p.to_string_lossy().to_string();
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Output to:");
                let mut out = self.output_path.clone();
                if text_input(ui, &mut out, "Carpeta de salida").changed() {
                    self.output_path = out;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new().pick_folder()
                {
                    self.output_path = p.to_string_lossy().to_string();
                }
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Options");
            ui.separator();

            if let Some(game) = state.selected_game() {
                ui.label(format!("Juego: {}", game.name));
                ui.label(format!("studiomdl: {}", game.studiomdl.to_string_lossy()));
            } else {
                ui.label(egui::RichText::new("No hay juego seleccionado").weak());
            }

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Direct options:");
                let mut opts = self.extra_opts.clone();
                if text_input(ui, &mut opts, "-fastbuild").changed() {
                    self.extra_opts = opts;
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                let can_run = state.selected_game().is_some()
                    && !self.qc_path.is_empty()
                    && !self.job_running;
                if can_run
                    && primary_button(ui, "Compile").clicked()
                    && let Some(game) = state.selected_game()
                {
                    self.job_running = true;
                    self.job_done = false;
                    self.job_error = None;
                    let qc = self.qc_path.clone();
                    let game = game.clone();
                    state.spawn_job("compile", move |sink, _cancel| {
                        compile_model_impl(&game, &qc, sink)
                    });
                    self.last_job_name = Some("compile".to_string());
                }
                if self.job_done && primary_button(ui, "Recompile").clicked() {
                    self.job_done = false;
                    self.job_error = None;
                    if let Some(game) = state.selected_game() {
                        self.job_running = true;
                        let qc = self.qc_path.clone();
                        let game = game.clone();
                        state.spawn_job("compile", move |sink, _cancel| {
                            compile_model_impl(&game, &qc, sink)
                        });
                        self.last_job_name = Some("compile".to_string());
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
