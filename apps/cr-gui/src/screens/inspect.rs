#![allow(dead_code)]

//! cr-gui::screens::inspect — pantalla "Inspector" (F-18).

use crate::app_state::AppState;
use crate::{card, primary_button, screen_title, secondary_button, text_input};

#[derive(Default)]
pub struct InspectScreen {
    model_path: String,
    summary: Option<cr_app::inspect::ModelSummary>,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
}

impl InspectScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Inspector");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("MDL:");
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

        ui.separator();

        if primary_button(ui, "Inspeccionar").clicked()
            && !self.model_path.is_empty()
            && !self.job_running
        {
            self.job_running = true;
            self.job_error = None;
            let model = self.model_path.clone();
            state.spawn_job("inspect", move |sink, _cancel| {
                crate::app_state::inspect_model_impl(std::path::Path::new(&model), sink).map(|_| ())
            });
        }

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

        if let Some(e) = &self.job_error {
            ui.label(egui::RichText::new(e).color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)));
        }

        if !state.log_messages().is_empty() {
            ui.separator();
            ui.label("Resultado:");
            for msg in state.log_messages().iter().rev().take(10) {
                ui.label(egui::RichText::new(msg).monospace().size(12.0));
            }
        }
    }
}
