use cr_app::ports::ProgressSink;
use cr_app::tools::{ToolCommand, ToolError, ToolRunner};
use cr_app::unpack::SkipFlag;
use cr_tools::job::JobRunner;
use cr_tools::native::NativeRunner;
use std::ffi::OsString;
use std::path::PathBuf;

struct RecordingSink {
    events: std::sync::Mutex<Vec<cr_app::ports::ProgressEvent>>,
}

impl RecordingSink {
    fn new() -> Self {
        Self {
            events: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn events(&self) -> Vec<cr_app::ports::ProgressEvent> {
        self.events.lock().unwrap().clone()
    }
}

impl ProgressSink for RecordingSink {
    fn report(&self, event: cr_app::ports::ProgressEvent) {
        self.events.lock().unwrap().push(event);
    }
}

#[test]
fn job_runner_delegates_to_inner_runner() {
    let inner = NativeRunner;
    let job = JobRunner::new(Box::new(inner));
    let cmd = ToolCommand {
        program: PathBuf::from("nonexistent_tool.exe"),
        args: Vec::new(),
        working_dir: None,
        env: Vec::new(),
    };
    let sink = RecordingSink::new();
    let cancel = SkipFlag::default();

    let result = job.run(&cmd, &sink, &cancel);
    assert!(matches!(result, Err(ToolError::NotFound(_))));
}

#[test]
fn job_runner_reports_progress_events() {
    let inner = NativeRunner;
    let job = JobRunner::new(Box::new(inner));
    let cmd = ToolCommand {
        program: PathBuf::from("cargo"),
        args: vec![OsString::from("nonexistent_command")],
        working_dir: None,
        env: Vec::new(),
    };
    let sink = RecordingSink::new();
    let cancel = SkipFlag::default();

    let result = job.run(&cmd, &sink, &cancel);
    assert!(matches!(result, Err(ToolError::Failed(_))));

    let events = sink.events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, cr_app::ports::ProgressEvent::Line(_)))
    );
}

#[test]
fn job_runner_respects_cancel() {
    let inner = NativeRunner;
    let job = JobRunner::new(Box::new(inner));
    let cmd = ToolCommand {
        program: PathBuf::from("nonexistent_tool.exe"),
        args: Vec::new(),
        working_dir: None,
        env: Vec::new(),
    };
    let sink = RecordingSink::new();
    let mut cancel = SkipFlag::default();
    cancel.request();

    let result = job.run(&cmd, &sink, &cancel);
    assert!(matches!(result, Err(ToolError::Cancelled)));
}
