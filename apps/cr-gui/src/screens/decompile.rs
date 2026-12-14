#![allow(dead_code)]

//! cr-gui::screens::decompile — pantalla de descompilación (F-02).
//!
//! View-model sin `egui`: acepta un MDL o una carpeta como entrada y una
//! carpeta de salida. Soporta modo batch (carpeta de entrada) y cancelación
//! por ítem.

use std::path::Path;

use crate::job::JobState;
use cr_app::ports::ProgressEvent;
use cr_app::unpack::SkipFlag;

/// Pantalla de descompilar.
///
/// Estado puro de view-model: rutas, estado del trabajo, eventos y modo
/// batch. `show` se implementa con `egui` en la capa de dibujo.
pub struct DecompileScreen {
    input: Option<String>,
    output: Option<String>,
    recursive: bool,
    is_batch: bool,
    job_state: JobState,
    events: Vec<ProgressEvent>,
    skip_flag: SkipFlag,
}

impl DecompileScreen {
    pub fn new() -> Self {
        Self {
            input: None,
            output: None,
            recursive: false,
            is_batch: false,
            job_state: JobState::Done,
            events: Vec::new(),
            skip_flag: SkipFlag::default(),
        }
    }

    /// Establece la ruta de entrada (archivo MDL o carpeta).
    pub fn set_input(&mut self, path: &str) {
        self.input = Some(path.to_string());
        self.is_batch = Self::looks_like_folder(path);
    }

    /// Establece la carpeta de salida.
    pub fn set_output(&mut self, path: &str) {
        self.output = Some(path.to_string());
    }

    /// Activa/desactiva descompilación recursiva de carpetas.
    pub fn set_recursive(&mut self, value: bool) {
        self.recursive = value;
    }

    /// Solicita omitir el ítem actual del batch.
    pub fn request_skip(&mut self) {
        self.skip_flag.request();
    }

    /// Devuelve `true` si el botón de ejecutar debe estar habilitado.
    pub fn run_enabled(&self) -> bool {
        self.input.is_some()
            && self.output.is_some()
            && !matches!(self.job_state, JobState::Running)
    }

    /// Devuelve `true` si la entrada es una carpeta (modo batch).
    pub fn is_batch(&self) -> bool {
        self.is_batch
    }

    pub fn input(&self) -> Option<&str> {
        self.input.as_deref()
    }

    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    pub fn job_state(&self) -> &JobState {
        &self.job_state
    }

    pub fn events(&self) -> &[ProgressEvent] {
        &self.events
    }

    /// Actualiza el estado del trabajo (llamado por la capa de dibujo al
    /// completar o fallar un `Job`).
    pub fn set_job_state(&mut self, state: JobState) {
        self.job_state = state;
    }

    /// Registra un evento de progreso.
    pub fn report_event(&mut self, event: ProgressEvent) {
        let finished = matches!(&event, ProgressEvent::Finished(_));
        self.events.push(event);
        if finished {
            self.skip_flag.take();
        }
    }

    /// Dibuja la pantalla con `egui`.
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Descompilar");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Entrada:");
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

        ui.checkbox(&mut self.recursive, "Recursivo");

        ui.separator();
        ui.label(format!("Modo batch: {}", self.is_batch));
        ui.label(format!("Ejecutar habilitado: {}", self.run_enabled()));
        ui.label(format!("Estado del trabajo: {:?}", self.job_state));

        if ui.button("Descompilar").clicked() && self.run_enabled() {
            // La lógica de ejecución se conecta en P5-T05 con el Job de cr-gui::job
            ui.label("Descompilación solicitada (pendiente de conexión con Job)");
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

    fn looks_like_folder(path: &str) -> bool {
        path.ends_with('/') || path.ends_with('\\') || Path::new(path).is_dir()
    }
}

impl Default for DecompileScreen {
    fn default() -> Self {
        Self::new()
    }
}
