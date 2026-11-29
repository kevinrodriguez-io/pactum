use std::env;
use std::path::Path;
use std::process::ExitCode;

mod add;
mod bindgen;
mod check;
mod diff;
mod init;
mod skill;

pub fn cli_main() -> ExitCode {
    #[cfg(feature = "bindgen")]
    if let Ok(mode) = env::var("PACTUM_INTERNAL_UNIFFI") {
        match mode.as_str() {
            "main" => {
                uniffi::uniffi_bindgen_main();
                return ExitCode::SUCCESS;
            }
            "swift" => {
                uniffi::uniffi_bindgen_swift();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unknown PACTUM_INTERNAL_UNIFFI mode `{other}`");
                return ExitCode::FAILURE;
            }
        }
    }

    let raw_args: Vec<String> = env::args().collect();
    let bin_is_cargo_subcommand = raw_args
        .first()
        .and_then(|p| Path::new(p).file_stem())
        .and_then(|s| s.to_str())
        .is_some_and(|stem| stem == "cargo-pactum");

    let mut args: Vec<String> = raw_args.into_iter().skip(1).collect();
    if bin_is_cargo_subcommand && args.first().is_some_and(|a| a == "pactum") {
        args.remove(0);
    }

    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return ExitCode::FAILURE;
    };

    let res = match cmd {
        "init" => init::run_init(&args[1..]),
        "add" => add::run_add(&args[1..]),
        "bindgen" => bindgen::run_bindgen(&args[1..]),
        "skill" => skill::run_skill(&args[1..]),
        "check" => check::run_check(&args[1..]),
        "diff" => diff::run_diff(&args[1..]),
        "schema" => diff::run_schema(&args[1..]),
        "typescript" | "ts" => diff::run_typescript(&args[1..]),
        "openapi" => diff::run_openapi(&args[1..]),
        "-V" | "--version" | "version" => {
            println!("cargo-pactum {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(0)
        }
        other => Err(format!("unknown subcommand `{other}` (run `cargo pactum --help`)")),
    };

    match res {
        Ok(0) => ExitCode::SUCCESS,
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn print_usage() {
    eprintln!(
        "cargo-pactum ({}): transport-free Rust contracts & shared business logic — scaffolding, bindgen, hygiene, and schema tools\n\
         \n\
         Usage (run as `cargo pactum <cmd>` or `pactum <cmd>`):\n\
         \tinit [name] [--dir <path>] [--with-logic] [--targets <csv>] [--no-skill] [--claude]\n\
         \tadd <model|operation|command|rule|logic> <name> [options]\n\
         \tbindgen --lang <python|kotlin|swift|wasm|node|go|cs> [--crate <pkg>] [--out <dir>] [--release]\n\
         \tskill [--dir <path>] [--global] [--claude]\n\
         \tcheck [--dir <path>] [--skill <dir>] [-p <crate>]\n\
         \tdiff [--refine <type>]... <old.idl.json> <new.idl.json>\n\
         \tschema <idl.json> [--format json-schema|agent-tools|typescript] [--out <file>]\n\
         \ttypescript <idl.json> [--out <file>]\n\
         \topenapi <idl.json> [--routes <routes.json>] [--out <file>]",
        env!("CARGO_PKG_VERSION")
    );
}
