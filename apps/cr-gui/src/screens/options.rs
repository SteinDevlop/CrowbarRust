#![allow(dead_code)]

//! cr-gui::screens::options — pantalla "Options" (F-21).

use crate::app_state::AppState;
use crate::{card, screen_title};

#[derive(Default)]
pub struct OptionsScreen {
    load_error: Option<String>,
    save_error: Option<String>,
}

impl OptionsScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Options");
        ui.separator();

        card(ui, |ui| {
            ui.label("Tema de la interfaz");
            ui.separator();

            ui.horizontal(|ui| {
                if ui
                    .radio_value(
                        &mut state.theme,
                        cr_app::tools::ThemeChoice::System,
                        "Sistema",
                    )
                    .changed()
                {
                    crate::theme::apply_theme(ui.ctx(), false);
                }
                if ui
                    .radio_value(&mut state.theme, cr_app::tools::ThemeChoice::Light, "Claro")
                    .changed()
                {
                    crate::theme::apply_theme(ui.ctx(), false);
                }
                if ui
                    .radio_value(&mut state.theme, cr_app::tools::ThemeChoice::Dark, "Oscuro")
                    .changed()
                {
                    crate::theme::apply_theme(ui.ctx(), true);
                }
            });

            ui.separator();
            ui.label(format!("Tema actual: {:?}", state.theme));

            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Guardar configuración").clicked() {
                    state.save_settings();
                }
                if ui.button("Cargar configuración").clicked() {
                    state.load_settings();
                }
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Juegos configurados");
            ui.separator();

            if state.games.is_empty() {
                ui.label("No hay juegos configurados.");
            } else {
                let rows: Vec<(usize, bool, String, String)> = state
                    .games
                    .iter()
                    .enumerate()
                    .map(|(i, game)| {
                        (
                            i,
                            state.selected_game == Some(i),
                            game.name.clone(),
                            format!("({:?})", game.engine),
                        )
                    })
                    .collect();
                for (i, selected, name, engine) in rows {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(selected, &name).clicked() {
                            state.select_game(i);
                        }
                        ui.label(engine);
                    });
                }
            }
        });
    }
}
