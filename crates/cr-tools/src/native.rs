//! cr-tools::native — ejecución de herramientas externas de forma nativa.

use cr_app::ports::ProgressSink;
use cr_app::tools::{ToolCommand, ToolError, ToolRunner};
use cr_app::unpack::SkipFlag;
use std::io::BufRead;
use std::process::{Command, Stdio};

/// Runner nativo: ejecuta procesos directamente en el SO host.
pub struct NativeRunner;

impl ToolRunner for NativeRunner {
    fn run(
        &self,
        command: &ToolCommand,
        progress: &dyn ProgressSink,
        cancel: &SkipFlag,
    ) -> Result<(), ToolError> {
        if cancel.is_cancelled() {
            return Err(ToolError::Cancelled);
        }

        let mut cmd = Command::new(&command.program);
        cmd.args(&command.args);
        if let Some(dir) = &command.working_dir {
            cmd.current_dir(dir);
        }
        for (key, value) in &command.env {
            cmd.env(key, value);
        }

        let mut child = match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
            Ok(child) => child,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(ToolError::NotFound(command.program.clone()));
            }
            Err(e) => return Err(ToolError::Io(e)),
        };

        // Leer stdout
        if let Some(stdout) = child.stdout.take() {
            let mut reader = std::io::BufReader::new(stdout);
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap_or(0) > 0 {
                let trimmed = line.trim_end().to_string();
                progress.report(cr_app::ports::ProgressEvent::Line(trimmed));
                line.clear();
            }
        }

        // Leer stderr
        if let Some(stderr) = child.stderr.take() {
            let mut reader = std::io::BufReader::new(stderr);
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap_or(0) > 0 {
                let trimmed = line.trim_end().to_string();
                progress.report(cr_app::ports::ProgressEvent::Line(trimmed));
                line.clear();
            }
        }

        let status = child.wait().map_err(ToolError::Io)?;

        if cancel.is_cancelled() {
            return Err(ToolError::Cancelled);
        }

        if status.success() {
            Ok(())
        } else {
            let code = status.code().unwrap_or(1);
            Err(ToolError::Failed(code))
        }
    }
}
