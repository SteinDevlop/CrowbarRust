#![allow(dead_code)]

//! cr-gui::screens::texture — pantalla de vista previa VTF (F-17).
//!
//! View-model sin `egui`: calcula el tamaño escalado de una textura
//! preservando el aspect ratio dentro de un viewport dado.

/// Pantalla de vista previa de texturas VTF.
pub struct TextureScreen {
    image_width: u32,
    image_height: u32,
    viewport_width: u32,
    viewport_height: u32,
}

impl TextureScreen {
    pub fn new() -> Self {
        Self {
            image_width: 0,
            image_height: 0,
            viewport_width: 0,
            viewport_height: 0,
        }
    }

    pub fn set_image_size(&mut self, width: u32, height: u32) {
        self.image_width = width;
        self.image_height = height;
    }

    pub fn set_viewport_size(&mut self, width: u32, height: u32) {
        self.viewport_width = width;
        self.viewport_height = height;
    }

    /// Calcula el tamaño escalado preservando el aspect ratio.
    ///
    /// Escala la imagen para que quepa dentro del viewport sin distorsión.
    pub fn scaled_size(&self) -> (u32, u32) {
        if self.image_width == 0 || self.image_height == 0 {
            return (0, 0);
        }
        if self.viewport_width == 0 || self.viewport_height == 0 {
            return (0, 0);
        }

        let scale_w = self.viewport_width as f64 / self.image_width as f64;
        let scale_h = self.viewport_height as f64 / self.image_height as f64;
        let scale = scale_w.min(scale_h);

        (
            (self.image_width as f64 * scale) as u32,
            (self.image_height as f64 * scale) as u32,
        )
    }

    /// Dibuja la pantalla con `egui`.
    #[allow(clippy::collapsible_if)]
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        ui.heading("Vista previa VTF");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Ancho imagen:");
            let mut w_edit = self.image_width.to_string();
            if ui.text_edit_singleline(&mut w_edit).changed() {
                if let Ok(w) = w_edit.parse::<u32>() {
                    self.set_image_size(w, self.image_height);
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("Alto imagen:");
            let mut h_edit = self.image_height.to_string();
            if ui.text_edit_singleline(&mut h_edit).changed() {
                if let Ok(h) = h_edit.parse::<u32>() {
                    self.set_image_size(self.image_width, h);
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("Ancho viewport:");
            let mut vw_edit = self.viewport_width.to_string();
            if ui.text_edit_singleline(&mut vw_edit).changed() {
                if let Ok(vw) = vw_edit.parse::<u32>() {
                    self.set_viewport_size(vw, self.viewport_height);
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("Alto viewport:");
            let mut vh_edit = self.viewport_height.to_string();
            if ui.text_edit_singleline(&mut vh_edit).changed() {
                if let Ok(vh) = vh_edit.parse::<u32>() {
                    self.set_viewport_size(self.viewport_width, vh);
                }
            }
        });

        let (sw, sh) = self.scaled_size();
        ui.separator();
        ui.label(format!(
            "Tamaño original: {} x {}",
            self.image_width, self.image_height
        ));
        ui.label(format!("Tamaño escalado: {} x {}", sw, sh));
        ui.label(format!(
            "Viewport: {} x {}",
            self.viewport_width, self.viewport_height
        ));
    }
}

impl Default for TextureScreen {
    fn default() -> Self {
        Self::new()
    }
}
