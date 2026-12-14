#![allow(dead_code)]

//! cr-gui::screens::unpack — pantalla de desempaquetado (F-12).
//!
//! View-model sin `egui`: acepta un paquete (VPK/GMA) como entrada y una
//! carpeta de salida. Soporta filtro opcional por nombre de archivo.

use crate::job::JobState;
use cr_app::ports::ProgressEvent;

/// Pantalla de desempaquetar.
pub struct UnpackScreen {
    input: Option<String>,
    output: Option<String>,
    filter: Option<String>,
    job_state: JobState,
    events: Vec<ProgressEvent>,
}

impl UnpackScreen {
    pub fn new() -> Self {
        Self {
            input: None,
            output: None,
            filter: None,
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

    pub fn set_filter(&mut self, pattern: &str) {
        self.filter = Some(pattern.to_string());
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

    pub fn filter(&self) -> Option<&str> {
        self.filter.as_deref()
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
        ui.heading("Desempaquetar");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Paquete:");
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
            ui.label("Filtro:");
            let filter_text = self.filter.as_deref().unwrap_or("");
            let mut filter_edit = filter_text.to_string();
            if ui.text_edit_singleline(&mut filter_edit).changed() {
                self.set_filter(&filter_edit);
            }
        });

        ui.separator();
        ui.label(format!("Ejecutar habilitado: {}", self.run_enabled()));
        ui.label(format!("Estado del trabajo: {:?}", self.job_state));

        if ui.button("Desempaquetar").clicked() && self.run_enabled() {
            // La lógica de ejecución se conecta en P5-T05 con el Job de cr-gui::job
            ui.label("Desempaquetado solicitado (pendiente de conexión con Job)");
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

impl Default for UnpackScreen {
    fn default() -> Self {
        Self::new()
    }
}
