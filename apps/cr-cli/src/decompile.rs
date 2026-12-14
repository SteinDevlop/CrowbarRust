//! cr-cli::decompile — comando de descompilación.

pub fn run_folder(
    folder: &str,
    output_dir: &str,
    recursive: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let _ = folder;
    let _ = output_dir;
    let _ = recursive;
    Ok(())
}

pub fn run_package(
    package_path: &str,
    output_dir: &str,
    model: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let _ = package_path;
    let _ = output_dir;
    let _ = model;
    Ok(())
}
