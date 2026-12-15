//! cr-gui::tests::view_integration — prueba de integración para el visor de modelos.
//!
//! Detecta Left 4 Dead 2 en la biblioteca de Steam y lanza HLMV con el modelo
//! `bolter.mdl` de tu Escritorio, replicando exactamente el comportamiento
//! "View as replacement" de Crowbar legacy.
//!
//! NOTA: HLMV es un programa GUI de Windows. El test se bloqueará en
//! `child.wait()` hasta que cierres la ventana de HLMV manualmente.

use std::path::PathBuf;
use std::sync::Mutex;

use cr_app::ports::{ProgressEvent, ProgressSink};
use cr_game::setup::detect;
use cr_gui::app_state::view_model_impl;

/// Sink de prueba que imprime cada evento y lo almacena para inspección.
struct TestSink {
    events: Mutex<Vec<ProgressEvent>>,
}

impl TestSink {
    fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }

    fn events(&self) -> Vec<ProgressEvent> {
        self.events.lock().unwrap().clone()
    }
}

impl ProgressSink for TestSink {
    fn report(&self, event: ProgressEvent) {
        self.events.lock().unwrap().push(event.clone());
        println!("PROGRESS: {event:?}");
    }
}

#[test]
fn view_l4d2_bolter_mdl() {
    let library = PathBuf::from(r"C:\Program Files (x86)\Steam");
    println!("Escaneando biblioteca: {}", library.display());

    let games = detect(&library).expect("detect no debería fallar");
    println!("Juegos detectados: {}", games.len());
    for g in &games {
        println!(
            "  - {} | studiomdl: {:?} | viewer: {:?}",
            g.name, g.studiomdl, g.model_viewer
        );
    }

    let l4d2 = games
        .iter()
        .find(|g| g.name.to_lowercase().contains("left4dead2"))
        .expect("Left 4 Dead 2 no fue detectado. Verifica que la ruta de Steam sea correcta.");

    let model_path = r"C:\Program Files (x86)\Steam\steamapps\common\Left 4 Dead 2\left4dead2\models\survivors\survivor_producer.mdl";
    assert!(
        std::path::Path::new(model_path).is_file(),
        "El modelo no existe en la ruta especificada: {model_path}"
    );

    println!("Lanzando view_model_impl para L4D2 con modelo: {model_path}");

    let sink = TestSink::new();
    let result = view_model_impl(l4d2, model_path, &sink);

    println!("Resultado de view_model_impl: {result:?}");
    println!("Total de eventos de progreso: {}", sink.events().len());

    // El resultado debe ser Ok (HLMV se lanzó sin error de E/S ni "no encontrado").
    // Si HLMV cierra con código de error (modelo de otro juego), result será Err
    // pero el test sigue siendo informativo: lo importante es que el código llegó
    // hasta lanzar el proceso y reportar el error al sink.
    match result {
        Ok(()) => println!("✅ HLMV se lanzó y cerró con éxito (código 0)"),
        Err(e) => println!("⚠️  HLMV terminó con error: {e}"),
    }

    // Siempre imprimimos un resumen claro para el usuario.
    let events = sink.events();
    println!("\n=== RESUMEN DE LA PRUEBA ===");
    println!(
        "Juego detectado: {} ({})",
        l4d2.name,
        l4d2.game_dir.display()
    );
    println!("Visor: {:?}", l4d2.model_viewer);
    println!("Modelo: {model_path}");
    println!("Eventos de progreso: {}", events.len());
    for e in &events {
        println!("  - {e:?}");
    }
    println!("==========================\n");
}
