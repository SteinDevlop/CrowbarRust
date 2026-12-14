//! cr-gui — binario de escritorio de CrowbarRust.
//!
//! Punto de entrada. La lógica de negocio vive en `cr-app`; `cr-gui` solo
//! conecta casos de uso con la interfaz de `egui`/`eframe`.

mod app;
mod job;
mod strings;

use cr_gui::job::Job;

fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        strings::title::APP,
        options,
        Box::new(|cc| Ok(Box::new(CrowbarApp::new(cc)))),
    );
}

/// Aplicación principal de la GUI.
#[allow(dead_code)]
struct CrowbarApp {
    jobs: Vec<Job>,
}

impl CrowbarApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self { jobs: Vec::new() }
    }
}

impl eframe::App for CrowbarApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let _ = ui;
        // Las pantallas se añadirán en P5-T02 a P5-T04.
    }
}
