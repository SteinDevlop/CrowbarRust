//! cr-tools::job — gestión de trabajos de herramientas externas.

use cr_app::ports::ProgressSink;
use cr_app::tools::{ToolCommand, ToolError, ToolRunner};
use cr_app::unpack::SkipFlag;

/// Ejecuta trabajos de herramientas externas delegando en un `ToolRunner`
/// concreto (nativo o mediante Proton).
pub struct JobRunner {
    runner: Box<dyn ToolRunner>,
}

impl JobRunner {
    pub fn new(runner: Box<dyn ToolRunner>) -> Self {
        Self { runner }
    }
}

impl ToolRunner for JobRunner {
    fn run(
        &self,
        command: &ToolCommand,
        progress: &dyn ProgressSink,
        cancel: &SkipFlag,
    ) -> Result<(), ToolError> {
        self.runner.run(command, progress, cancel)
    }
}
