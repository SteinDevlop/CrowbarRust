use cr_app::ports::ProgressEvent;
use cr_gui::job::{Job, JobState};

fn crate_relative_path(name: &str) -> cr_app::ports::RelPath {
    cr_app::ports::RelPath::new(name).unwrap()
}

#[test]
fn job_reports_events_in_order() {
    let mut job = Job::spawn(|sink, cancel| {
        sink.report(ProgressEvent::Started(crate_relative_path("model.mdl")));
        if cancel.is_cancelled() {
            return Err("cancelled".to_string());
        }
        sink.report(ProgressEvent::Line("loading".to_string()));
        sink.report(ProgressEvent::Finished(crate_relative_path("model.mdl")));
        Ok(())
    });

    // El job corre en segundo plano; poll debe devolver Running al principio.
    let state = job.poll();
    assert!(matches!(state, JobState::Running));

    // Dar tiempo al hilo para terminar.
    std::thread::sleep(std::time::Duration::from_millis(50));
    let state = job.poll();
    assert!(matches!(state, JobState::Done));

    let events = job.events();
    assert_eq!(events.len(), 3);
    assert!(matches!(
        events[0],
        cr_app::ports::ProgressEvent::Started(_)
    ));
    assert!(matches!(events[1], cr_app::ports::ProgressEvent::Line(_)));
    assert!(matches!(
        events[2],
        cr_app::ports::ProgressEvent::Finished(_)
    ));
}

#[test]
fn panicking_job_becomes_failed() {
    let mut job = Job::spawn(|_sink, _cancel| {
        panic!("boom");
    });
    std::thread::sleep(std::time::Duration::from_millis(50));
    let state = job.poll();
    assert!(matches!(state, JobState::Failed(_)));
}

#[test]
fn cancel_reaches_job() {
    let mut job = Job::spawn(|sink, cancel| {
        sink.report(ProgressEvent::Started(crate_relative_path("model.mdl")));
        // Simular trabajo largo que revisa cancelación.
        for _ in 0..1000 {
            if cancel.is_cancelled() {
                return Err("cancelled".to_string());
            }
        }
        sink.report(ProgressEvent::Finished(crate_relative_path("model.mdl")));
        Ok(())
    });

    job.cancel();
    std::thread::sleep(std::time::Duration::from_millis(50));
    let state = job.poll();
    assert!(matches!(state, JobState::Cancelled));
}

#[test]
fn log_is_capped() {
    let mut job = Job::spawn(|sink, _cancel| {
        for i in 0..15000 {
            sink.report(ProgressEvent::Line(format!("line {i}")));
        }
        Ok(())
    });

    std::thread::sleep(std::time::Duration::from_millis(100));
    let state = job.poll();
    assert!(matches!(state, JobState::Done));

    let events = job.events();
    let line_events: Vec<_> = events
        .into_iter()
        .filter(|e| matches!(e, cr_app::ports::ProgressEvent::Line(_)))
        .collect();
    assert!(
        line_events.len() <= 10000,
        "log supera el tope de 10 000: {}",
        line_events.len()
    );
}
