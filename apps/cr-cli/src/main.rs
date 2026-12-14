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
//!   cr-cli compile <game_dir> <qc_file>
//!   cr-cli view <game_dir> <model.mdl>
//!   cr-cli launch <game_dir>
//!   cr-cli inspect <model.mdl> [--json]
//!   cr-cli pack <folder> --format vpk|gma -o <file>
//!   cr-cli texture <vtf> -o <png>
//!   cr-cli check <game_dir> <model.mdl>
//!   cr-cli find <game_dir> <relative_path>

use std::process::ExitCode;

use cr_app::check::Finding;
use cr_app::tools::ToolRunner;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("usage: cr-cli <command> [args]");
        eprintln!(
            "commands: decompile, unpack, list, versions, console, compile, view, launch, inspect, pack, texture, check, find"
        );
        return ExitCode::from(2);
    }

    match args[1].as_str() {
        "decompile" => cmd_decompile(&args[2..]),
        "unpack" => cmd_unpack(&args[2..]),
        "list" => cmd_list(&args[2..]),
        "versions" => cmd_versions(),
        "console" => cmd_console(),
        "compile" => cmd_compile(&args[2..]),
        "view" => cmd_view(&args[2..]),
        "launch" => cmd_launch(&args[2..]),
        "inspect" => cmd_inspect(&args[2..]),
        "pack" => cmd_pack(&args[2..]),
        "texture" => cmd_texture(&args[2..]),
        "check" => cmd_check(&args[2..]),
        "find" => cmd_find(&args[2..]),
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

fn cmd_compile(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("usage: cr-cli compile <game_dir> <qc_file>");
        return ExitCode::from(2);
    }
    let game_dir = &args[0];
    let qc_file = &args[1];

    let games = match cr_game::setup::detect(std::path::Path::new(game_dir)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("compile failed: cannot detect game: {e}");
            return ExitCode::from(1);
        }
    };

    let Some(game) = games.into_iter().next() else {
        eprintln!("compile failed: no game found in {game_dir}");
        return ExitCode::from(1);
    };

    let runner = cr_tools::JobRunner::new(Box::new(cr_tools::NativeRunner));
    let sink = cr_tools_cli_sink();
    let cancel = cr_app::unpack::SkipFlag::default();

    let cmd = cr_app::tools::ToolCommand {
        program: game.studiomdl,
        args: vec![std::ffi::OsString::from(qc_file)],
        working_dir: Some(game.game_dir.clone()),
        env: Vec::new(),
    };

    match runner.run(&cmd, &sink, &cancel) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("compile failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_view(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("usage: cr-cli view <game_dir> <model.mdl>");
        return ExitCode::from(2);
    }
    let game_dir = &args[0];
    let model = &args[1];

    let games = match cr_game::setup::detect(std::path::Path::new(game_dir)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("view failed: cannot detect game: {e}");
            return ExitCode::from(1);
        }
    };

    let Some(game) = games.into_iter().next() else {
        eprintln!("view failed: no game found in {game_dir}");
        return ExitCode::from(1);
    };

    let Some(viewer) = game.model_viewer else {
        eprintln!("view failed: no model viewer configured for {game_dir}");
        return ExitCode::from(1);
    };

    let runner = cr_tools::JobRunner::new(Box::new(cr_tools::NativeRunner));
    let sink = cr_tools_cli_sink();
    let cancel = cr_app::unpack::SkipFlag::default();

    let cmd = cr_app::tools::ToolCommand {
        program: viewer,
        args: vec![std::ffi::OsString::from(model)],
        working_dir: Some(game.game_dir.clone()),
        env: Vec::new(),
    };

    match runner.run(&cmd, &sink, &cancel) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("view failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_launch(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: cr-cli launch <game_dir>");
        return ExitCode::from(2);
    }
    let game_dir = &args[0];

    let games = match cr_game::setup::detect(std::path::Path::new(game_dir)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("launch failed: cannot detect game: {e}");
            return ExitCode::from(1);
        }
    };

    let Some(game) = games.into_iter().next() else {
        eprintln!("launch failed: no game found in {game_dir}");
        return ExitCode::from(1);
    };

    let Some(executable) = game.executable else {
        eprintln!("launch failed: no executable configured for {game_dir}");
        return ExitCode::from(1);
    };

    let runner = cr_tools::JobRunner::new(Box::new(cr_tools::NativeRunner));
    let sink = cr_tools_cli_sink();
    let cancel = cr_app::unpack::SkipFlag::default();

    let cmd = cr_app::tools::ToolCommand {
        program: executable,
        args: Vec::new(),
        working_dir: Some(game.game_dir.clone()),
        env: Vec::new(),
    };

    match runner.run(&cmd, &sink, &cancel) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("launch failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_inspect(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: cr-cli inspect <model.mdl> [--json]");
        return ExitCode::from(2);
    };
    if path.starts_with("--") {
        eprintln!("usage: cr-cli inspect <model.mdl> [--json]");
        return ExitCode::from(2);
    }
    let json = args.iter().any(|arg| arg == "--json");
    match cr_cli::inspect::run(path, json) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("inspect failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_pack(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: cr-cli pack <folder> --format vpk|gma -o <file>");
        return ExitCode::from(2);
    }
    let folder = &args[0];
    let format = args
        .iter()
        .position(|a| a == "--format")
        .and_then(|i| args.get(i + 1));
    let output = args
        .iter()
        .position(|a| a == "-o")
        .and_then(|i| args.get(i + 1));
    let (Some(format), Some(output)) = (format, output) else {
        eprintln!("usage: cr-cli pack <folder> --format vpk|gma -o <file>");
        return ExitCode::from(2);
    };
    match cr_cli::pack::run(folder, format, output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pack failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_texture(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: cr-cli texture <vtf> -o <png>");
        return ExitCode::from(2);
    }
    let vtf = &args[0];
    let output = args
        .iter()
        .position(|a| a == "-o")
        .and_then(|i| args.get(i + 1));
    let Some(output) = output else {
        eprintln!("usage: cr-cli texture <vtf> -o <png>");
        return ExitCode::from(2);
    };
    match cr_cli::texture::run(vtf, output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("texture failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_check(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("usage: cr-cli check <game_dir> <model.mdl>");
        return ExitCode::from(2);
    }
    match cr_cli::check::run(&args[0], &args[1]) {
        Ok(findings) => {
            for finding in &findings {
                match finding {
                    Finding::ChecksumMismatch(companion) => {
                        println!("checksum mismatch: {companion:?}");
                    }
                    Finding::MissingCompanion(companion) => {
                        println!("missing companion: {companion:?}");
                    }
                    Finding::MissingMaterial(material) => {
                        println!("missing material: {material}");
                    }
                    Finding::MissingTexture { material, texture } => {
                        println!("missing texture: {texture} (material {material})");
                    }
                }
            }
            if findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("check failed: {e}");
            ExitCode::from(2)
        }
    }
}

fn cmd_find(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("usage: cr-cli find <game_dir> <relative_path>");
        return ExitCode::from(2);
    }
    match cr_cli::find::run(&args[0], &args[1]) {
        Ok(paths) => {
            for path in paths {
                println!("{path}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("find failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn cr_tools_cli_sink() -> impl cr_app::ports::ProgressSink {
    struct CliSink;
    impl cr_app::ports::ProgressSink for CliSink {
        fn report(&self, event: cr_app::ports::ProgressEvent) {
            match event {
                cr_app::ports::ProgressEvent::Started(p) => {
                    eprintln!("started: {}", p.as_str());
                }
                cr_app::ports::ProgressEvent::Line(line) => {
                    eprintln!("{line}");
                }
                cr_app::ports::ProgressEvent::Finished(p) => {
                    eprintln!("finished: {}", p.as_str());
                }
                cr_app::ports::ProgressEvent::Failed(p, msg) => {
                    eprintln!("failed: {} — {msg}", p.as_str());
                }
                cr_app::ports::ProgressEvent::Warning(w) => {
                    eprintln!("warning: {w:?}");
                }
            }
        }
    }
    CliSink
}
