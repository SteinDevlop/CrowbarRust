//! cr-package::opener — implementación de `PackageOpener` para VPK y GMA.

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

/// Abre paquetes GMA (Garry's Mod Addon) del disco.
#[derive(Debug, Default, Clone, Copy)]
pub struct GmaOpener;

impl PackageOpener for GmaOpener {
    fn open(&self, path: &Path) -> Result<Box<dyn PackageReader>, PackageError> {
        crate::gma::open(path)
    }
}
