#![allow(dead_code)]

//! cr-gui — binario de escritorio de CrowbarRust.
//!
//! Punto de entrada. La lógica de negocio vive en `cr-app`; `cr-gui` solo
//! conecta casos de uso con la interfaz de `egui`/`eframe`.

mod app;
mod job;
mod screens;
mod strings;
mod theme;

use cr_gui::app::AppContext;
use cr_gui::job::Job;
use cr_gui::screens::{
    AutorigScreen, CheckScreen, CompileScreen, DecompileScreen, GamesScreen, InspectScreen,
    OptionsScreen, PackScreen, TextureScreen, UnpackScreen, ViewScreen,
};

fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        strings::title::APP,
        options,
        Box::new(|cc| Ok(Box::new(CrowbarApp::new(cc)))),
    );
}

/// Aplicación principal de la GUI.
struct CrowbarApp {
    jobs: Vec<Job>,
    app_ctx: AppContext,
    active_screen: ActiveScreen,
    games: GamesScreen,
    compile: CompileScreen,
    view: ViewScreen,
    options: OptionsScreen,
    decompile: DecompileScreen,
    unpack: UnpackScreen,
    pack: PackScreen,
    inspect: InspectScreen,
    check: CheckScreen,
    texture: TextureScreen,
    autorig: AutorigScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ActiveScreen {
    #[default]
    Games,
    Compile,
    View,
    Options,
    Decompile,
    Unpack,
    Pack,
    Inspect,
    Check,
    Texture,
    Autorig,
}

impl CrowbarApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            jobs: Vec::new(),
            app_ctx: AppContext::default(),
            active_screen: ActiveScreen::default(),
            games: GamesScreen::default(),
            compile: CompileScreen::default(),
            view: ViewScreen::default(),
            options: OptionsScreen::default(),
            decompile: DecompileScreen::default(),
            unpack: UnpackScreen::default(),
            pack: PackScreen::default(),
            inspect: InspectScreen::default(),
            check: CheckScreen::default(),
            texture: TextureScreen::default(),
            autorig: AutorigScreen,
        }
    }
}

impl eframe::App for CrowbarApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Menú lateral con botones para cada pantalla
        egui::Panel::left("nav_panel")
            .default_size(180.0)
            .show(ui, |ui| {
                ui.heading(strings::title::APP);
                ui.separator();

                if ui.button("Juegos").clicked() {
                    self.active_screen = ActiveScreen::Games;
                }
                if ui.button("Compilar").clicked() {
                    self.active_screen = ActiveScreen::Compile;
                }
                if ui.button("Ver").clicked() {
                    self.active_screen = ActiveScreen::View;
                }
                if ui.button("Opciones").clicked() {
                    self.active_screen = ActiveScreen::Options;
                }
                if ui.button("Descompilar").clicked() {
                    self.active_screen = ActiveScreen::Decompile;
                }
                if ui.button("Desempaquetar").clicked() {
                    self.active_screen = ActiveScreen::Unpack;
                }
                if ui.button("Empaquetar").clicked() {
                    self.active_screen = ActiveScreen::Pack;
                }
                if ui.button("Inspector").clicked() {
                    self.active_screen = ActiveScreen::Inspect;
                }
                if ui.button("Revisión").clicked() {
                    self.active_screen = ActiveScreen::Check;
                }
                if ui.button("Vista previa VTF").clicked() {
                    self.active_screen = ActiveScreen::Texture;
                }
                if ui.button("Autorig").clicked() {
                    self.active_screen = ActiveScreen::Autorig;
                }

                ui.separator();
                ui.label(format!("Pantalla: {:?}", self.active_screen));
            });

        // Contenido principal
        egui::CentralPanel::default().show(ui, |ui| match self.active_screen {
            ActiveScreen::Games => self.games.show(ui, &mut self.app_ctx),
            ActiveScreen::Compile => self.compile.show(ui, &mut self.app_ctx),
            ActiveScreen::View => self.view.show(ui, &mut self.app_ctx),
            ActiveScreen::Options => self.options.show(ui, &mut self.app_ctx),
            ActiveScreen::Decompile => self.decompile.show(ui, &mut self.app_ctx),
            ActiveScreen::Unpack => self.unpack.show(ui, &mut self.app_ctx),
            ActiveScreen::Pack => self.pack.show(ui, &mut self.app_ctx),
            ActiveScreen::Inspect => self.inspect.show(ui, &mut self.app_ctx),
            ActiveScreen::Check => self.check.show(ui, &mut self.app_ctx),
            ActiveScreen::Texture => self.texture.show(ui, &mut self.app_ctx),
            ActiveScreen::Autorig => self.autorig.show(ui, &mut self.app_ctx),
        });
    }
}
