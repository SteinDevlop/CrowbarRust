//! cr-tools::proton — ejecución de herramientas a través de Proton.

use crate::native::NativeRunner;
use cr_app::ports::ProgressSink;
use cr_app::tools::{ToolCommand, ToolError, ToolRunner};
use cr_app::unpack::SkipFlag;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Runner de Proton: ejecuta herramientas de Windows a través de Proton en Linux.
pub struct ProtonRunner {
    proton: PathBuf,
    compat_data: PathBuf,
    steam_root: PathBuf,
    inner: NativeRunner,
}

impl ProtonRunner {
    pub fn new(proton: PathBuf, compat_data: PathBuf, steam_root: PathBuf) -> Self {
        Self {
            proton,
            compat_data,
            steam_root,
            inner: NativeRunner,
        }
    }

    /// Convierte una ruta de Unix a formato de ruta de Windows (Z:\...)
    pub fn to_wine_path(path: &Path) -> OsString {
        let s = path.to_string_lossy();
        if s.starts_with('/') {
            let windows = format!("Z:{}", s.replace('/', "\\"));
            OsString::from(windows)
        } else {
            OsString::from(s.as_ref())
        }
    }
}

impl ToolRunner for ProtonRunner {
    fn run(
        &self,
        command: &ToolCommand,
        progress: &dyn ProgressSink,
        cancel: &SkipFlag,
    ) -> Result<(), ToolError> {
        let mut proton_cmd = ToolCommand {
            program: self.proton.clone(),
            args: vec![OsString::from("run")],
            working_dir: None,
            env: vec![
                (
                    OsString::from("STEAM_COMPAT_DATA_PATH"),
                    OsString::from(&self.compat_data),
                ),
                (
                    OsString::from("STEAM_COMPAT_CLIENT_INSTALL_PATH"),
                    OsString::from(&self.steam_root),
                ),
            ],
        };

        // Añadir argumentos del comando original, mapeando rutas a Z:\
        for arg in &command.args {
            proton_cmd.args.push(Self::to_wine_path(Path::new(arg)));
        }

        self.inner.run(&proton_cmd, progress, cancel)
    }
}
