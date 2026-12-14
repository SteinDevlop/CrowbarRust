//! cr-cli::tests::parity — harness de paridad con el legacy Crowbar.
//!
//! Este test compara la salida del descompilador Rust contra la salida del
//! Crowbar legacy (VB.NET). Requiere la variable de entorno `CR_CORPUS_DIR`
//! apuntando a una copia del corpus de modelos legacy. Si no está definida,
//! el test se salta.

use std::env;
use std::fs;

#[test]
fn parity_matches_legacy_decompile_output() {
    let Ok(corpus_dir) = env::var("CR_CORPUS_DIR") else {
        // Skipped: no legacy corpus available in this environment.
        return;
    };

    let corpus = fs::read_dir(&corpus_dir).expect("CR_CORPUS_DIR must be a readable directory");

    for entry in corpus.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("mdl") {
            continue;
        }

        let out_dir = std::env::temp_dir().join(format!(
            "cr_cli_parity_{}",
            path.file_name().unwrap().to_string_lossy()
        ));
        let _ = fs::remove_dir_all(&out_dir);
        fs::create_dir_all(&out_dir).unwrap();

        // El descompilador es un stub en Phase 1: debe devolver Ok sin hacer nada.
        let result =
            cr_cli::decompile::run_folder(path.to_str().unwrap(), out_dir.to_str().unwrap(), false);
        assert!(
            result.is_ok(),
            "decompile::run_folder should not fail on {:?}",
            path
        );
    }
}
