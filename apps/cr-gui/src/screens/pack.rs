#![allow(dead_code)]

//! cr-gui::screens::pack — pantalla de empaquetado (F-11).
//!
//! View-model sin `egui`: acepta una carpeta de entrada y un archivo de
//! salida (VPK o GMA).

use crate::job::JobState;
use cr_app::ports::ProgressEvent;

/// Formato de paquete de salida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackFormat {
    Vpk,
    Gma,
}

/// Pantalla de empaquetar.
pub struct PackScreen {
    input: Option<String>,
    output: Option<String>,
    format: PackFormat,
    job_state: JobState,
    events: Vec<ProgressEvent>,
}

impl PackScreen {
    pub fn new() -> Self {
        Self {
            input: None,
            output: None,
            format: PackFormat::Vpk,
            job_state: JobState::Done,
            events: Vec::new(),
        }
    }

    pub fn set_input(&mut self, path: &str) {
        self.input = Some(path.to_string());
    }

    pub fn set_output(&mut self, path: &str) {
        self.output = Some(path.to_string());
    }

    pub fn set_format(&mut self, format: PackFormat) {
        self.format = format;
    }

    pub fn run_enabled(&self) -> bool {
        self.input.is_some()
            && self.output.is_some()
            && !matches!(self.job_state, JobState::Running)
    }

    pub fn input(&self) -> Option<&str> {
        self.input.as_deref()
    }

    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    pub fn format(&self) -> PackFormat {
        self.format
    }

    pub fn job_state(&self) -> &JobState {
        &self.job_state
    }

    pub fn events(&self) -> &[ProgressEvent] {
        &self.events
    }

    pub fn set_job_state(&mut self, state: JobState) {
        self.job_state = state;
    }

    pub fn report_event(&mut self, event: ProgressEvent) {
        self.events.push(event);
    }

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Empaquetar");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Carpeta:");
            let input_text = self.input.as_deref().unwrap_or("");
            let mut input_edit = input_text.to_string();
            if ui.text_edit_singleline(&mut input_edit).changed() {
                self.set_input(&input_edit);
            }
        });

        ui.horizontal(|ui| {
            ui.label("Salida:");
            let output_text = self.output.as_deref().unwrap_or("");
            let mut output_edit = output_text.to_string();
            if ui.text_edit_singleline(&mut output_edit).changed() {
                self.set_output(&output_edit);
            }
        });

        ui.horizontal(|ui| {
            ui.label("Formato:");
            ui.radio_value(&mut self.format, PackFormat::Vpk, "VPK");
            ui.radio_value(&mut self.format, PackFormat::Gma, "GMA");
        });

        ui.separator();
        ui.label(format!("Ejecutar habilitado: {}", self.run_enabled()));
        ui.label(format!("Estado del trabajo: {:?}", self.job_state));

        if ui.button("Empaquetar").clicked() && self.run_enabled() {
            // La lógica de ejecución se conecta en P5-T05 con el Job de cr-gui::job
            ui.label("Empaquetado solicitado (pendiente de conexión con Job)");
        }

        if !self.events.is_empty() {
            ui.separator();
            ui.label("Eventos:");
            for event in &self.events {
                match event {
                    ProgressEvent::Started(p) => ui.label(format!("Iniciado: {}", p.as_str())),
                    ProgressEvent::Line(line) => ui.label(line),
                    ProgressEvent::Finished(p) => ui.label(format!("Finalizado: {}", p.as_str())),
                    ProgressEvent::Failed(p, msg) => ui.colored_label(
                        egui::Color32::RED,
                        format!("Error en {}: {msg}", p.as_str()),
                    ),
                    ProgressEvent::Warning(w) => {
                        ui.colored_label(egui::Color32::YELLOW, format!("Advertencia: {w:?}"))
                    }
                };
            }
        }
    }
}

impl Default for PackScreen {
    fn default() -> Self {
        Self::new()
    }
}
