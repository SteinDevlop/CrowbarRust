//! cr-package::opener — implementación de `PackageOpener` para VPK.

use std::path::Path;

use cr_app::package::{PackageError, PackageOpener, PackageReader};

/// Abre paquetes VPK del disco.
#[derive(Debug, Default, Clone, Copy)]
pub struct VpkOpener;

impl PackageOpener for VpkOpener {
    fn open(&self, path: &Path) -> Result<Box<dyn PackageReader>, PackageError> {
        crate::vpk::open(path)
    }
}
