#![allow(dead_code)]

//! cr-gui::screens::pack — pantalla "Pack" (F-11).

use crate::app_state::AppState;
use crate::{card, primary_button, screen_title, secondary_button, text_input};

pub struct PackScreen {
    input_path: String,
    output_path: String,
    format: String,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
}

impl Default for PackScreen {
    fn default() -> Self {
        Self {
            input_path: String::new(),
            output_path: String::new(),
            format: "vpk".to_string(),
            job_running: false,
            job_done: false,
            job_error: None,
        }
    }
}

impl PackScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Pack");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("Input");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Folder:");
                let mut input = self.input_path.clone();
                if text_input(ui, &mut input, "Carpeta de entrada").changed() {
                    self.input_path = input;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new().pick_folder()
                {
                    self.input_path = p.to_string_lossy().to_string();
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Output:");
                let mut out = self.output_path.clone();
                if text_input(ui, &mut out, "Archivo de salida (.vpk/.gma)").changed() {
                    self.output_path = out;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new().save_file()
                {
                    self.output_path = p.to_string_lossy().to_string();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Format:");
                ui.radio_value(&mut self.format, "vpk".to_string(), "VPK");
                ui.radio_value(&mut self.format, "gma".to_string(), "GMA");
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Acción");
            ui.separator();

            ui.horizontal(|ui| {
                let can_run = !self.input_path.is_empty()
                    && !self.output_path.is_empty()
                    && !self.job_running;
                if can_run && primary_button(ui, "Pack").clicked() {
                    self.job_running = true;
                    self.job_done = false;
                    self.job_error = None;
                    let input = self.input_path.clone();
                    let output = self.output_path.clone();
                    let format = self.format.clone();
                    state.spawn_job("pack", move |sink, _cancel| {
                        crate::app_state::pack_folder_impl(
                            std::path::Path::new(&input),
                            std::path::Path::new(&output),
                            &format,
                            sink,
                        )
                    });
                }
                if self.job_done && primary_button(ui, "Run Again").clicked() {
                    self.job_done = false;
                    self.job_error = None;
                    self.job_running = true;
                    let input = self.input_path.clone();
                    let output = self.output_path.clone();
                    let format = self.format.clone();
                    state.spawn_job("pack", move |sink, _cancel| {
                        crate::app_state::pack_folder_impl(
                            std::path::Path::new(&input),
                            std::path::Path::new(&output),
                            &format,
                            sink,
                        )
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
