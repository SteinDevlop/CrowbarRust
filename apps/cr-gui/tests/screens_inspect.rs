//! cr-gui::tests::screens_inspect — pruebas de pantallas de inspector, revisión,
//! VTF y autorigger (P5-T04).

use cr_app::inspect::ModelSummary;
use cr_gui::screens::autorig::AutorigScreen;
use cr_gui::screens::inspect::InspectScreen;
use cr_gui::screens::texture::TextureScreen;

#[test]
fn inspector_formats_summary() {
    let mut screen = InspectScreen::new();
    screen.set_summary(ModelSummary {
        name: "testmdl".to_string(),
        version: 48,
        checksum: 7,
        bones: 2,
        materials: 1,
        body_parts: 2,
        sequences: 3,
        triangles_per_lod: vec![2, 4],
    });

    let text = screen.formatted_text();
    assert!(text.contains("testmdl"));
    assert!(text.contains("48"));
    assert!(text.contains("7"));
    assert!(text.contains("2"));
    assert!(text.contains("1"));
    assert!(text.contains("2"));
    assert!(text.contains("3"));
    assert!(text.contains("2, 4"));
}

#[test]
fn texture_screen_keeps_aspect_ratio() {
    let mut screen = TextureScreen::new();
    screen.set_image_size(100, 50);
    screen.set_viewport_size(200, 200);

    let (w, h) = screen.scaled_size();
    // 100x50 en 200x200 → escala por ancho: 200x100 (aspect ratio 2:1 preservado)
    assert_eq!(w, 200);
    assert_eq!(h, 100);
}

#[test]
fn autorig_screen_exposes_no_actions() {
    let screen = AutorigScreen::new();
    assert_eq!(screen.category_count(), 3);
    assert!(!screen.has_active_buttons());
    assert_eq!(screen.status(), "No disponible");
}
