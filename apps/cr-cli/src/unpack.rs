//! cr-cli::unpack — comando de desempaquetado.

pub fn run(
    package_path: &str,
    output_dir: &str,
    filter: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let _ = package_path;
    let _ = output_dir;
    let _ = filter;
    Ok(())
}
