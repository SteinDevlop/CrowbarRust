//! cr-gui::tests::screens_files — pruebas de view-model para las pantallas
//! de descompilar, desempaquetar y empaquetar (P5-T02).

use cr_app::ports::ProgressEvent;
use cr_gui::job::JobState;
use cr_gui::screens::decompile::DecompileScreen;
use cr_gui::screens::pack::PackScreen;
use cr_gui::screens::unpack::UnpackScreen;

#[test]
fn run_disabled_until_input_and_output() {
    let mut screen = DecompileScreen::new();
    assert!(!screen.run_enabled());

    screen.set_input("model.mdl");
    assert!(!screen.run_enabled());

    screen.set_output("out");
    assert!(screen.run_enabled());
}

#[test]
fn run_disabled_while_job_running() {
    let mut screen = DecompileScreen::new();
    screen.set_input("model.mdl");
    screen.set_output("out");
    assert!(screen.run_enabled());

    screen.set_job_state(JobState::Running);
    assert!(!screen.run_enabled());

    screen.set_job_state(JobState::Done);
    assert!(screen.run_enabled());
}

#[test]
fn dropped_folder_switches_to_batch() {
    let mut screen = DecompileScreen::new();
    screen.set_input("models/");
    assert!(screen.is_batch());
}

#[test]
fn skip_current_keeps_batch_running() {
    let mut screen = DecompileScreen::new();
    screen.set_input("models/");
    screen.set_output("out/");
    screen.request_skip();
    assert!(screen.is_batch());
    assert!(screen.run_enabled());
}

#[test]
fn dropped_non_ascii_path_is_preserved() {
    let mut screen = DecompileScreen::new();
    screen.set_input("モデル.mdl");
    assert_eq!(screen.input(), Some("モデル.mdl"));
    screen.set_output(" salida ");
    assert_eq!(screen.output(), Some(" salida "));
}

// --- UnpackScreen ---

#[test]
fn unpack_run_disabled_until_input_and_output() {
    let mut screen = UnpackScreen::new();
    assert!(!screen.run_enabled());

    screen.set_input("package.vpk");
    assert!(!screen.run_enabled());

    screen.set_output("out");
    assert!(screen.run_enabled());
}

#[test]
fn unpack_preserves_filter() {
    let mut screen = UnpackScreen::new();
    screen.set_input("package.vpk");
    screen.set_output("out");
    screen.set_filter("materials");
    assert_eq!(screen.filter(), Some("materials"));
}

// --- PackScreen ---

#[test]
fn pack_run_disabled_until_input_and_output() {
    let mut screen = PackScreen::new();
    assert!(!screen.run_enabled());

    screen.set_input("folder");
    assert!(!screen.run_enabled());

    screen.set_output("out.vpk");
    assert!(screen.run_enabled());
}

#[test]
fn pack_default_format_is_vpk() {
    let screen = PackScreen::new();
    assert_eq!(screen.format(), cr_gui::screens::pack::PackFormat::Vpk);
}

#[test]
fn pack_progress_events_collected() {
    let mut screen = PackScreen::new();
    screen.set_input("folder");
    screen.set_output("out.vpk");

    screen.report_event(ProgressEvent::Started(
        cr_app::ports::RelPath::new("a.txt").unwrap(),
    ));
    screen.report_event(ProgressEvent::Finished(
        cr_app::ports::RelPath::new("a.txt").unwrap(),
    ));

    let events: Vec<_> = screen.events().iter().collect();
    assert_eq!(events.len(), 2);
    assert!(matches!(events[0], ProgressEvent::Started(_)));
    assert!(matches!(events[1], ProgressEvent::Finished(_)));
}
