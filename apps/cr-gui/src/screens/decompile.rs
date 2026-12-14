#![allow(dead_code)]

//! cr-gui::screens::decompile — pantalla "Decompile" (F-02).

use crate::app_state::AppState;
use crate::{card, primary_button, screen_title, secondary_button, text_input};

#[derive(Default)]
pub struct DecompileScreen {
    input_path: String,
    output_path: String,
    recursive: bool,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
}

impl DecompileScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Decompile");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("Input");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("MDL / Folder:");
                let mut input = self.input_path.clone();
                if text_input(ui, &mut input, "Ruta al MDL o carpeta").changed() {
                    self.input_path = input;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new()
                        .add_filter("MDL files", &["mdl"])
                        .pick_file()
                {
                    self.input_path = p.to_string_lossy().to_string();
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Output:");
                let mut output = self.output_path.clone();
                if text_input(ui, &mut output, "Carpeta de salida").changed() {
                    self.output_path = output;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new().pick_folder()
                {
                    self.output_path = p.to_string_lossy().to_string();
                }
            });

            ui.checkbox(&mut self.recursive, "Recursivo (subcarpetas)");
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Acción");
            ui.separator();

            ui.horizontal(|ui| {
                let can_run = !self.input_path.is_empty()
                    && !self.output_path.is_empty()
                    && !self.job_running;
                if can_run && primary_button(ui, "Decompile").clicked() {
                    self.job_running = true;
                    self.job_done = false;
                    self.job_error = None;
                    let input = self.input_path.clone();
                    let output = self.output_path.clone();
                    let recursive = self.recursive;
                    state.spawn_job("decompile", move |sink, _cancel| {
                        crate::app_state::decompile_model_impl(&input, &output, recursive, sink)
                    });
                }
                if self.job_done && primary_button(ui, "Run Again").clicked() {
                    self.job_done = false;
                    self.job_error = None;
                    self.job_running = true;
                    let input = self.input_path.clone();
                    let output = self.output_path.clone();
                    let recursive = self.recursive;
                    state.spawn_job("decompile", move |sink, _cancel| {
                        crate::app_state::decompile_model_impl(&input, &output, recursive, sink)
                    });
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
