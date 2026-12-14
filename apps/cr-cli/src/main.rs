//! cr-cli — binario de consola de CrowbarRust.
//!
//! Punto de entrada. Toda la lógica vive en crates/ y apps/ lo conecta.
//!
//! Uso:
//!   cr-cli decompile folder <source> <output> [--recursive]
//!   cr-cli decompile package <package> <output> [--model <name>]
//!   cr-cli unpack <package> <output> [--filter <pattern>]
//!   cr-cli list <package>
//!   cr-cli versions
//!   cr-cli console

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("usage: cr-cli <command> [args]");
        eprintln!("commands: decompile, unpack, list, versions, console");
        return ExitCode::from(2);
    }

    match args[1].as_str() {
        "decompile" => cmd_decompile(&args[2..]),
        "unpack" => cmd_unpack(&args[2..]),
        "list" => cmd_list(&args[2..]),
        "versions" => cmd_versions(),
        "console" => cmd_console(),
        _ => {
            eprintln!("unknown command: {}", args[1]);
            ExitCode::from(2)
        }
    }
}

fn cmd_decompile(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: cr-cli decompile <folder|package> <source> <output> [options]");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "folder" => {
            if args.len() < 3 {
                eprintln!("usage: cr-cli decompile folder <source> <output> [--recursive]");
                return ExitCode::from(2);
            }
            let source = &args[1];
            let output = &args[2];
            let recursive = args.iter().any(|a| a == "--recursive");
            match cr_cli::decompile::run_folder(source, output, recursive) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("decompile folder failed: {e}");
                    ExitCode::from(1)
                }
            }
        }
        "package" => {
            if args.len() < 3 {
                eprintln!("usage: cr-cli decompile package <package> <output> [--model <name>]");
                return ExitCode::from(2);
            }
            let package = &args[1];
            let output = &args[2];
            let model = args
                .iter()
                .position(|a| a == "--model")
                .and_then(|i| args.get(i + 1))
                .map(|s| s.as_str());
            match cr_cli::decompile::run_package(package, output, model) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("decompile package failed: {e}");
                    ExitCode::from(1)
                }
            }
        }
        _ => {
            eprintln!("unknown decompile target: {}", args[0]);
            ExitCode::from(2)
        }
    }
}

fn cmd_unpack(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("usage: cr-cli unpack <package> <output> [--filter <pattern>]");
        return ExitCode::from(2);
    }
    let package = &args[0];
    let output = &args[1];
    let filter = args
        .iter()
        .position(|a| a == "--filter")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str());
    match cr_cli::unpack::run(package, output, filter) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("unpack failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_list(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: cr-cli list <package>");
        return ExitCode::from(2);
    }
    match cr_cli::list::run(&args[0]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("list failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_versions() -> ExitCode {
    match cr_cli::versions::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("versions failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_console() -> ExitCode {
    match cr_cli::console::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("console: {e}");
            ExitCode::from(1)
        }
    }
}
