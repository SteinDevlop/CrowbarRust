//! cr-cli::versions — lista de versiones MDL soportadas.

/// Versiones de MDL soportadas por el descompilador (Phase 1: v44–v49).
pub const SUPPORTED_VERSIONS: &[u32] = &[44, 45, 46, 47, 48, 49];

/// Imprime las versiones MDL soportadas en stdout.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    println!("Supported MDL versions:");
    for &v in SUPPORTED_VERSIONS {
        println!("  v{v}");
    }
    Ok(())
}
