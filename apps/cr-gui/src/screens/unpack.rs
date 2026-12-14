#![allow(dead_code)]

//! cr-gui::screens::unpack — pantalla "Unpack" (F-12).

use crate::app_state::AppState;
use crate::{card, primary_button, screen_title, secondary_button, text_input};

#[derive(Default)]
pub struct UnpackScreen {
    package_path: String,
    output_path: String,
    filter: String,
    job_running: bool,
    job_done: bool,
    job_error: Option<String>,
}

impl UnpackScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Unpack");
        ui.separator();

        state.reap_jobs();

        card(ui, |ui| {
            ui.label("Package");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Package:");
                let mut pkg = self.package_path.clone();
                if text_input(ui, &mut pkg, "Ruta al .vpk o .gma").changed() {
                    self.package_path = pkg;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new()
                        .add_filter("VPK/GMA", &["vpk", "gma"])
                        .pick_file()
                {
                    self.package_path = p.to_string_lossy().to_string();
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Output:");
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

            ui.horizontal(|ui| {
                ui.label("Filter:");
                let mut f = self.filter.clone();
                if text_input(ui, &mut f, "Ej: materials (opcional)").changed() {
                    self.filter = f;
                }
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Acción");
            ui.separator();

            ui.horizontal(|ui| {
                let can_run = !self.package_path.is_empty()
                    && !self.output_path.is_empty()
                    && !self.job_running;
                if can_run && primary_button(ui, "Unpack").clicked() {
                    self.job_running = true;
                    self.job_done = false;
                    self.job_error = None;
                    let pkg = self.package_path.clone();
                    let out = self.output_path.clone();
                    let filter = if self.filter.is_empty() {
                        None
                    } else {
                        Some(self.filter.clone())
                    };
                    state.spawn_job("unpack", move |sink, _cancel| {
                        crate::app_state::unpack_package_impl(
                            std::path::Path::new(&pkg),
                            std::path::Path::new(&out),
                            filter.as_deref(),
                            sink,
                        )
                        .map(|_| ())
                    });
                }
                if self.job_done && primary_button(ui, "Run Again").clicked() {
                    self.job_done = false;
                    self.job_error = None;
                    self.job_running = true;
                    let pkg = self.package_path.clone();
                    let out = self.output_path.clone();
                    let filter = if self.filter.is_empty() {
                        None
                    } else {
                        Some(self.filter.clone())
                    };
                    state.spawn_job("unpack", move |sink, _cancel| {
                        crate::app_state::unpack_package_impl(
                            std::path::Path::new(&pkg),
                            std::path::Path::new(&out),
                            filter.as_deref(),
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
