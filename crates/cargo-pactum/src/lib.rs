use std::env;
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

mod add;
mod bindgen;
mod check;
mod config;
mod dev;
mod diff;
mod doctor;
mod idl;
mod init;
mod skill;

#[derive(Parser, Debug)]
#[command(
    name = "cargo-pactum",
    bin_name = "cargo pactum",
    version,
    about = "Transport-free Rust contracts & shared business logic: scaffolding, bindgen, hygiene, and schema tools",
    arg_required_else_help = true
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Command {
    /// Scaffold a new pactum workspace or contract crate
    Init(init::InitArgs),
    /// Add a model, operation, command, rule, or logic function to a contract crate
    Add(add::AddArgs),
    /// Generate UniFFI, WASM, or Node.js bindings for a contract crate
    Bindgen(bindgen::BindgenArgs),
    /// Install the embedded pactum agent skill
    Skill(skill::SkillArgs),
    /// Verify contract/logic crates are IO-free and validate skill metadata
    Check(check::CheckArgs),
    /// Diagnose Rust, target toolchains, UniFFI alignment, and pactum.toml health
    Doctor(doctor::DoctorArgs),
    /// Watch contract/logic crates and incrementally sync check, artifacts, and bindings
    Dev(dev::DevArgs),
    /// Extract ContractCatalog IDL JSON directly from a contract crate
    Idl(idl::IdlArgs),
    /// Diff two contract IDL JSON catalogs and report breaking/non-breaking changes
    Diff(diff::DiffArgs),
    /// Render JSON Schema, Agent Tools, TypeScript, or a TypeScript client from an IDL file or `-p <crate>`
    Schema(diff::SchemaArgs),
    /// Render TypeScript definitions (or a transport-agnostic typed client with `--client`) from an IDL file or `-p <crate>`
    #[command(visible_alias = "ts")]
    Typescript(diff::TypescriptArgs),
    /// Render OpenAPI 3.1 JSON from an IDL file or `-p <crate>`
    Openapi(diff::OpenapiArgs),
    /// Print cargo-pactum version
    #[command(hide = true)]
    Version,
}

fn exit_code_from_i32(code: i32) -> ExitCode {
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        match u8::try_from(code) {
            Ok(0) | Err(_) => ExitCode::FAILURE,
            Ok(byte) => ExitCode::from(byte),
        }
    }
}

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

    let mut parse_args: Vec<String> = Vec::with_capacity(raw_args.len());
    parse_args.push("cargo-pactum".to_string());
    let mut tail = raw_args.into_iter().skip(1);
    if bin_is_cargo_subcommand {
        if let Some(first) = tail.next() {
            if first != "pactum" {
                parse_args.push(first);
            }
        }
    }
    parse_args.extend(tail);

    let cli = match Cli::try_parse_from(parse_args) {
        Ok(cli) => cli,
        Err(err) => {
            let code = err.exit_code();
            let _ = err.print();
            return exit_code_from_i32(code);
        }
    };

    let res = match cli.command {
        Command::Init(args) => init::run_init_args(args),
        Command::Add(args) => add::run_add_args(args),
        Command::Bindgen(args) => bindgen::run_bindgen_args(args),
        Command::Skill(args) => skill::run_skill_args(args),
        Command::Check(args) => check::run_check_args(args),
        Command::Doctor(args) => doctor::run_doctor_args(args),
        Command::Dev(args) => dev::run_dev_args(args),
        Command::Idl(args) => idl::run_idl_args(args),
        Command::Diff(args) => diff::run_diff_args(args),
        Command::Schema(args) => diff::run_schema_args(args),
        Command::Typescript(args) => diff::run_typescript_args(args),
        Command::Openapi(args) => diff::run_openapi_args(args),
        Command::Version => {
            println!("cargo-pactum {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
    };

    match res {
        Ok(code) => exit_code_from_i32(code),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
