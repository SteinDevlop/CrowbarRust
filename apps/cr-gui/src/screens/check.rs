#![allow(dead_code)]

//! cr-gui::screens::check — pantalla "Check" (F-15).

use crate::app_state::AppState;
use crate::{card, primary_button, screen_title, secondary_button, text_input};

#[derive(Default)]
pub struct CheckScreen {
    game_dir: String,
    model_path: String,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
    findings: Vec<cr_app::check::Finding>,
}

impl CheckScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Check");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("Input");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Game Dir:");
                let mut gd = self.game_dir.clone();
                if text_input(ui, &mut gd, "Carpeta del juego").changed() {
                    self.game_dir = gd;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new().pick_folder()
                {
                    self.game_dir = p.to_string_lossy().to_string();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Model:");
                let mut mp = self.model_path.clone();
                if text_input(ui, &mut mp, "Ruta relativa al .mdl").changed() {
                    self.model_path = mp;
                }
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Acción");
            ui.separator();

            ui.horizontal(|ui| {
                let can_run =
                    !self.game_dir.is_empty() && !self.model_path.is_empty() && !self.job_running;
                if can_run && primary_button(ui, "Check").clicked() {
                    self.job_running = true;
                    self.job_done = false;
                    self.job_error = None;
                    self.findings.clear();
                    let gd = self.game_dir.clone();
                    let mp = self.model_path.clone();
                    state.spawn_job("check", move |sink, _cancel| {
                        crate::app_state::check_model_impl(
                            std::path::Path::new(&gd),
                            std::path::Path::new(&mp),
                            sink,
                        )
                        .map(|_| ())
                    });
                }
                if self.job_done && primary_button(ui, "Run Again").clicked() {
                    self.job_done = false;
                    self.job_error = None;
                    self.job_running = true;
                    let gd = self.game_dir.clone();
                    let mp = self.model_path.clone();
                    state.spawn_job("check", move |sink, _cancel| {
                        crate::app_state::check_model_impl(
                            std::path::Path::new(&gd),
                            std::path::Path::new(&mp),
                            sink,
                        )
                        .map(|_| ())
                    });
                }
                if let Some(e) = &self.job_error {
                    ui.label(
                        egui::RichText::new(e).color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)),
                    );
                }
            });

            ui.separator();
            ui.label(format!("Hallazgos: {}", self.findings.len()));
            for f in &self.findings {
                match f {
                    cr_app::check::Finding::ChecksumMismatch(c) => {
                        ui.label(
                            egui::RichText::new(format!("Checksum mismatch: {c:?}"))
                                .color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)),
                        );
                    }
                    cr_app::check::Finding::MissingCompanion(c) => {
                        ui.label(
                            egui::RichText::new(format!("Missing companion: {c:?}"))
                                .color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)),
                        );
                    }
                    cr_app::check::Finding::MissingMaterial(m) => {
                        ui.label(
                            egui::RichText::new(format!("Missing material: {m}"))
                                .color(egui::Color32::from_rgb(0xF8, 0x71, 0x71)),
                        );
                    }
                    cr_app::check::Finding::MissingTexture { material, texture } => {
                        ui.label(
                            egui::RichText::new(format!(
                                "Missing texture: {texture} (material {material})"
                            ))
                            .color(egui::Color32::from_rgb(0xDC, 0x26, 0x26)),
                        );
                    }
                }
            }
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
