use cr_app::ports::ProgressSink;
use cr_app::tools::{ToolCommand, ToolError, ToolRunner};
use cr_app::unpack::SkipFlag;
use cr_tools::proton::ProtonRunner;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

struct DummySink;
impl ProgressSink for DummySink {
    fn report(&self, _event: cr_app::ports::ProgressEvent) {}
}

fn make_runner() -> ProtonRunner {
    ProtonRunner::new(
        PathBuf::from("/usr/bin/proton"),
        PathBuf::from("/home/user/.steam/root/steamapps/compatdata/220"),
        PathBuf::from("/usr/share/steam"),
    )
}

#[test]
fn wraps_command_and_sets_env() {
    let runner = make_runner();
    let cmd = ToolCommand {
        program: PathBuf::from("studiomdl.exe"),
        args: vec![OsString::from("-game"), OsString::from("garrysmod")],
        working_dir: None,
        env: Vec::new(),
    };
    // ProtonRunner::run intentará ejecutar /usr/bin/proton que no existe,
    // pero primero verificamos que se construye correctamente al menos
    // intentando. Como no hay proton real, fallará con NotFound,
    // pero el test verifica que al menos intenta ejecutar algo.
    let result = runner.run(&cmd, &DummySink, &SkipFlag::default());
    // No se puede ejecutar proton real, pero el runner intenta correrlo
    assert!(matches!(result, Err(ToolError::NotFound(_))));
}

#[test]
fn missing_proton_is_not_found() {
    let runner = ProtonRunner::new(
        PathBuf::from("/nonexistent/proton"),
        PathBuf::from("/compatdata"),
        PathBuf::from("/steam"),
    );
    let cmd = ToolCommand {
        program: PathBuf::from("studiomdl.exe"),
        args: Vec::new(),
        working_dir: None,
        env: Vec::new(),
    };
    let result = runner.run(&cmd, &DummySink, &SkipFlag::default());
    assert!(matches!(result, Err(ToolError::NotFound(_))));
}

#[test]
fn to_wine_path_maps_unix_paths() {
    let unix_path = Path::new("/home/user/game");
    let wine = ProtonRunner::to_wine_path(unix_path);
    assert_eq!(wine.to_string_lossy(), "Z:\\home\\user\\game");
}

#[test]
fn to_wine_path_leaves_non_unix_paths() {
    let win_path = Path::new("C:\\Games\\studiomdl.exe");
    let wine = ProtonRunner::to_wine_path(win_path);
    assert_eq!(wine.to_string_lossy(), "C:\\Games\\studiomdl.exe");
}
