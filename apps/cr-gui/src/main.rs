#![allow(dead_code)]
#![allow(clippy::new_without_default)]

//! cr-gui — binario de escritorio de CrowbarRust.
//! Punto de entrada. Usa la librería `cr_gui` (estado, pantallas y widgets).

use cr_app::tools::ThemeChoice;
use cr_gui::{
    app_state::{AppState, TomlSettingsStore},
    apply_theme,
    screens::{
        AutorigScreen, CheckScreen, CompileScreen, DecompileScreen, GamesScreen, InspectScreen,
        OptionsScreen, PackScreen, TextureScreen, UnpackScreen, ViewScreen,
    },
};

fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "CrowbarRust",
        options,
        Box::new(|cc| Ok(Box::new(CrowbarApp::new(cc)))),
    );
}

/// Aplicación principal de la GUI.
struct CrowbarApp {
    app_state: AppState,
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
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let store = TomlSettingsStore::default();
        let app_state = AppState::new(Box::new(store));

        // Aplicar tema inicial
        let dark = matches!(app_state.theme, ThemeChoice::Dark);
        apply_theme(&cc.egui_ctx, dark);

        Self {
            app_state,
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
        // Barra lateral de navegación (mockup: left sidebar)
        egui::Panel::left("nav_panel").show(ui, |ui| {
            ui.heading(egui::RichText::new("CrowbarRust").size(18.0).strong());
            ui.separator();

            ui.label(
                egui::RichText::new("Library")
                    .strong()
                    .size(11.0)
                    .color(egui::Color32::from_gray(150)),
            );
            if ui.button("Set Up Games").clicked() {
                self.active_screen = ActiveScreen::Games;
            }
            ui.button("Download").clicked();
            if ui.button("Unpack").clicked() {
                self.active_screen = ActiveScreen::Unpack;
            }

            ui.separator();
            ui.label(
                egui::RichText::new("Model")
                    .strong()
                    .size(11.0)
                    .color(egui::Color32::from_gray(150)),
            );
            if ui.button("Preview").clicked() {
                self.active_screen = ActiveScreen::Texture;
            }
            if ui.button("Decompile").clicked() {
                self.active_screen = ActiveScreen::Decompile;
            }
            if ui.button("Compile").clicked() {
                self.active_screen = ActiveScreen::Compile;
            }
            if ui.button("Autorig").clicked() {
                self.active_screen = ActiveScreen::Autorig;
            }
            if ui.button("View").clicked() {
                self.active_screen = ActiveScreen::View;
            }

            ui.separator();
            ui.label(
                egui::RichText::new("Release")
                    .strong()
                    .size(11.0)
                    .color(egui::Color32::from_gray(150)),
            );
            if ui.button("Pack").clicked() {
                self.active_screen = ActiveScreen::Pack;
            }
            ui.button("Publish").clicked();

            ui.separator();
            ui.label(
                egui::RichText::new("App")
                    .strong()
                    .size(11.0)
                    .color(egui::Color32::from_gray(150)),
            );
            if ui.button("Options").clicked() {
                self.active_screen = ActiveScreen::Options;
            }
            ui.button("Help").clicked();
            ui.button("About").clicked();
            ui.button("Update").clicked();

            ui.separator();
            if ui.button("Theme").clicked() {
                let is_dark = matches!(self.app_state.theme, ThemeChoice::Dark);
                self.app_state.theme = if is_dark {
                    ThemeChoice::Light
                } else {
                    ThemeChoice::Dark
                };
                apply_theme(ui.ctx(), !is_dark);
            }
        });

        // Contenido principal
        egui::CentralPanel::default().show(ui, |ui| match self.active_screen {
            ActiveScreen::Games => self.games.show(ui, &mut self.app_state),
            ActiveScreen::Compile => self.compile.show(ui, &mut self.app_state),
            ActiveScreen::View => self.view.show(ui, &mut self.app_state),
            ActiveScreen::Options => self.options.show(ui, &mut self.app_state),
            ActiveScreen::Decompile => self.decompile.show(ui, &mut self.app_state),
            ActiveScreen::Unpack => self.unpack.show(ui, &mut self.app_state),
            ActiveScreen::Pack => self.pack.show(ui, &mut self.app_state),
            ActiveScreen::Inspect => self.inspect.show(ui, &mut self.app_state),
            ActiveScreen::Check => self.check.show(ui, &mut self.app_state),
            ActiveScreen::Texture => self.texture.show(ui, &mut self.app_state),
            ActiveScreen::Autorig => self.autorig.show(ui, &mut self.app_state),
        });
    }
}
