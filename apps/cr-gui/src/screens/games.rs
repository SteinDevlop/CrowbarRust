#![allow(dead_code)]

//! cr-gui::screens::games — pantalla "Set Up Games" (F-09).

use crate::app_state::AppState;
use crate::{card, primary_button, screen_title, secondary_button, text_input};

/// Pantalla de selección de juegos.
#[derive(Default)]
pub struct GamesScreen {
    library_path: String,
}

impl GamesScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        screen_title(ui, "Set Up Games");
        ui.separator();

        card(ui, |ui| {
            ui.label("Biblioteca de Steam");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Ruta:");
                let mut path = self.library_path.clone();
                if text_input(ui, &mut path, "Ruta a Steam library").changed() {
                    self.library_path = path;
                }
                if secondary_button(ui, "Examinar...").clicked()
                    && let Some(p) = rfd::FileDialog::new().pick_folder()
                {
                    self.library_path = p.to_string_lossy().to_string();
                }
            });

            ui.separator();

            if primary_button(ui, "Detectar juegos").clicked() && !self.library_path.is_empty() {
                let path = std::path::PathBuf::from(&self.library_path);
                state.detect_games(&path);
            }

            ui.separator();
            ui.label(format!("Juegos: {}", state.games.len()));

            if !state.games.is_empty() {
                egui::Grid::new("games_grid").striped(true).show(ui, |ui| {
                    ui.label("Nombre");
                    ui.label("Motor");
                    ui.end_row();
                    let rows: Vec<(usize, bool, String, String)> = state
                        .games
                        .iter()
                        .enumerate()
                        .map(|(i, game)| {
                            (
                                i,
                                state.selected_game == Some(i),
                                game.name.clone(),
                                format!("{:?}", game.engine),
                            )
                        })
                        .collect();
                    for (i, selected, name, engine) in rows {
                        if ui.selectable_label(selected, &name).clicked() {
                            state.select_game(i);
                        }
                        ui.label(engine);
                        ui.end_row();
                    }
                });
                if let Some(sel) = state.selected_game().map(|g| g.name.clone()) {
                    ui.label(format!("Seleccionado: {sel}"));
                }
            }

            ui.separator();
            if state.selected_game.is_some() && primary_button(ui, "Usar este juego").clicked() {
                state.log("Juego listo.");
            }
        });

        if !state.log_messages().is_empty() {
            ui.separator();
            ui.label("Eventos:");
            for msg in state.log_messages().iter().rev().take(10) {
                ui.label(egui::RichText::new(msg).monospace().size(12.0));
            }
        }
    }
}
