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

    pub fn show(&mut self, _ui: &mut egui::Ui, _ctx: &mut crate::app::AppContext) {
        // Dibujo con egui en P5-T05.
    }
}

impl Default for TextureScreen {
    fn default() -> Self {
        Self::new()
    }
}
