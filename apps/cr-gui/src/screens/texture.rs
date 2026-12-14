#![allow(dead_code)]

//! cr-gui::screens::texture — pantalla "Preview" (F-17).

use crate::{card, screen_title, text_input};

#[derive(Default)]
pub struct TextureScreen {
    image_width: u32,
    image_height: u32,
    viewport_width: u32,
    viewport_height: u32,
}

impl TextureScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, _state: &mut crate::app_state::AppState) {
        screen_title(ui, "Preview VTF");
        ui.separator();

        card(ui, |ui| {
            ui.label("Image Size");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Width:");
                let mut w = self.image_width.to_string();
                if text_input(ui, &mut w, "Ancho").changed()
                    && let Ok(v) = w.parse::<u32>()
                {
                    self.image_width = v;
                }
            });

            ui.horizontal(|ui| {
                ui.label("Height:");
                let mut h = self.image_height.to_string();
                if text_input(ui, &mut h, "Alto").changed()
                    && let Ok(v) = h.parse::<u32>()
                {
                    self.image_height = v;
                }
            });
        });

        ui.separator();

        card(ui, |ui| {
            ui.label("Viewport");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Width:");
                let mut vw = self.viewport_width.to_string();
                if text_input(ui, &mut vw, "Ancho del viewport").changed()
                    && let Ok(v) = vw.parse::<u32>()
                {
                    self.viewport_width = v;
                }
            });

            ui.horizontal(|ui| {
                ui.label("Height:");
                let mut vh = self.viewport_height.to_string();
                if text_input(ui, &mut vh, "Alto del viewport").changed()
                    && let Ok(v) = vh.parse::<u32>()
                {
                    self.viewport_height = v;
                }
            });
        });

        ui.separator();

        let (sw, sh) = Self::scaled_size(
            self.image_width,
            self.image_height,
            self.viewport_width,
            self.viewport_height,
        );

        card(ui, |ui| {
            ui.label("Scaled Size");
            ui.separator();

            ui.label(format!(
                "Original: {} x {}",
                self.image_width, self.image_height
            ));
            ui.label(format!("Scaled: {} x {}", sw, sh));
            ui.label(format!(
                "Viewport: {} x {}",
                self.viewport_width, self.viewport_height
            ));

            if self.image_width > 0 && self.image_height > 0 {
                let aspect = self.image_width as f64 / self.image_height as f64;
                ui.label(format!("Aspect ratio: {aspect:.2}:1"));
            }

            if sw > 0 && sh > 0 {
                let rect =
                    egui::Rect::from_min_size(ui.cursor().min, egui::vec2(sw as f32, sh as f32));
                ui.painter()
                    .rect_filled(rect, 4.0, egui::Color32::from_rgb(0xE8, 0x77, 0x2E));
                ui.label(
                    egui::RichText::new("Preview (red = texture placeholder)")
                        .weak()
                        .size(11.0),
                );
            }
        });
    }

    fn scaled_size(iw: u32, ih: u32, vw: u32, vh: u32) -> (u32, u32) {
        if iw == 0 || ih == 0 || vw == 0 || vh == 0 {
            return (0, 0);
        }
        let scale_w = vw as f64 / iw as f64;
        let scale_h = vh as f64 / ih as f64;
        let scale = scale_w.min(scale_h);
        ((iw as f64 * scale) as u32, (ih as f64 * scale) as u32)
    }
}
