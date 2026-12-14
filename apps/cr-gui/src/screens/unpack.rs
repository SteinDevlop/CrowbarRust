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

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Las pantallas se dibujan en P5-T02; el view-model es testeable
        // sin llamar a este método.
    }
}

impl Default for UnpackScreen {
    fn default() -> Self {
        Self::new()
    }
}
