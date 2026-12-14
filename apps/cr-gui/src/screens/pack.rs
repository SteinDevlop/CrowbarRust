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

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Las pantallas se dibujan en P5-T02; el view-model es testeable
        // sin llamar a este método.
    }
}

impl Default for PackScreen {
    fn default() -> Self {
        Self::new()
    }
}
