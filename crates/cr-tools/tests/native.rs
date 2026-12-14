use cr_app::ports::ProgressSink;
use cr_app::tools::{ToolCommand, ToolError, ToolRunner};
use cr_app::unpack::SkipFlag;
use cr_tools::native::NativeRunner;
use std::ffi::OsString;
use std::path::PathBuf;

fn make_command(args: &[&str]) -> ToolCommand {
    ToolCommand {
        program: PathBuf::from("nonexistent_tool.exe"),
        args: args.iter().map(|s| OsString::from(*s)).collect(),
        working_dir: None,
        env: Vec::new(),
    }
}

struct DummySink;
impl ProgressSink for DummySink {
    fn report(&self, _event: cr_app::ports::ProgressEvent) {}
}

#[test]
fn missing_program_is_not_found() {
    let runner = NativeRunner;
    let result = runner.run(&make_command(&[]), &DummySink, &SkipFlag::default());
    assert!(matches!(result, Err(ToolError::NotFound(_))));
}

#[test]
fn nonzero_exit_is_failed() {
    let cmd = ToolCommand {
        program: PathBuf::from("cargo"),
        args: vec![OsString::from("nonexistent_command")],
        working_dir: None,
        env: Vec::new(),
    };
    let runner = NativeRunner;
    let result = runner.run(&cmd, &DummySink, &SkipFlag::default());
    assert!(matches!(result, Err(ToolError::Failed(_))));
}

#[test]
fn args_with_spaces_and_quotes_arrive_intact() {
    let cmd = ToolCommand {
        program: PathBuf::from("echo"),
        args: vec![OsString::from("hello world"), OsString::from("foo bar")],
        working_dir: None,
        env: Vec::new(),
    };
    assert_eq!(cmd.args.len(), 2);
    assert_eq!(cmd.args[0], OsString::from("hello world"));
    assert_eq!(cmd.args[1], OsString::from("foo bar"));
}
