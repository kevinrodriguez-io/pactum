use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Args;
use pactum_annotations::{FieldSchema, InvariantSpec, ModelKind, ModelSchema};
use pactum_core::{
    render_agent_tools_json, render_json_schema, render_openapi_json, render_typescript,
    render_typescript_client, render_typescript_client_with, ContractCatalog, RouteBinding,
    TypeScriptClientOptions,
};

static NEXT_WT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Args, Debug, Clone)]
pub(crate) struct SchemaArgs {
    /// Contract IDL JSON file path (if omitted, extracts IDL from `-p`/`--dir` crate)
    pub idl: Option<String>,
    /// Output format (json-schema, agent-tools, typescript, typescript-client)
    #[arg(long, default_value = "json-schema")]
    pub format: String,
    /// Contract crate package name when extracting directly without an IDL file
    #[arg(long = "crate", short = 'p', conflicts_with = "idl")]
    pub crate_name: Option<String>,
    /// Workspace or crate directory when extracting directly
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features when extracting directly
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Pass `--offline` to Cargo when extracting directly
    #[arg(long)]
    pub offline: bool,
    /// Output file path (prints to stdout if omitted)
    #[arg(long, short = 'o')]
    pub out: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub(crate) struct TypescriptArgs {
    /// Contract IDL JSON file path (if omitted, extracts IDL from `-p`/`--dir` crate)
    pub idl: Option<String>,
    /// Contract crate package name when extracting directly without an IDL file
    #[arg(long = "crate", short = 'p', conflicts_with = "idl")]
    pub crate_name: Option<String>,
    /// Workspace or crate directory when extracting directly
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features when extracting directly
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Pass `--offline` to Cargo when extracting directly
    #[arg(long)]
    pub offline: bool,
    /// Generate a thin, transport-agnostic typed TypeScript HTTP/WebSocket client importing runtime helpers from `pactum-client` instead of `.d.ts` declarations only
    #[arg(long)]
    pub client: bool,
    /// Import contract types from this module specifier (e.g. `./types.ts`) instead of inlining them (requires `--client`)
    #[arg(long = "types-import", requires = "client")]
    pub types_import: Option<String>,
    /// Override the runtime package specifier imported by `--client` (defaults to `pactum-client`)
    #[arg(long = "runtime-import", requires = "client")]
    pub runtime_import: Option<String>,
    /// Output file path (prints to stdout if omitted)
    #[arg(long, short = 'o')]
    pub out: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub(crate) struct OpenapiArgs {
    /// Contract IDL JSON file path (if omitted, extracts IDL from `-p`/`--dir` crate)
    pub idl: Option<String>,
    /// Optional routes JSON override path
    #[arg(long)]
    pub routes: Option<String>,
    /// Contract crate package name when extracting directly without an IDL file
    #[arg(long = "crate", short = 'p', conflicts_with = "idl")]
    pub crate_name: Option<String>,
    /// Workspace or crate directory when extracting directly
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features when extracting directly
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Pass `--offline` to Cargo when extracting directly
    #[arg(long)]
    pub offline: bool,
    /// Output file path (prints to stdout if omitted)
    #[arg(long, short = 'o')]
    pub out: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub(crate) struct DiffArgs {
    /// Allow nominal refinement for comma-separated or repeated type names
    #[arg(long = "refine", value_name = "TYPE")]
    pub refine: Vec<String>,
    /// Git ref (branch, tag, or commit) to compare against
    #[arg(long = "against", value_name = "GIT_REF")]
    pub against: Option<String>,
    /// Contract crate package name when diffing live against `--against`
    #[arg(long = "crate", short = 'p')]
    pub crate_name: Option<String>,
    /// Workspace or crate directory when diffing live against `--against`
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features when extracting IDL against `--against`
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Pass `--offline` to Cargo when extracting IDL against `--against`
    #[arg(long)]
    pub offline: bool,
    /// Contract IDL files: `<old.idl.json> <new.idl.json>`, or `<idl.json>` (or none) with `--against`
    #[arg(value_name = "IDL")]
    pub files: Vec<String>,
}

fn load_idl_catalog(
    idl_path: Option<&str>,
    crate_name: Option<&str>,
    dir: &Path,
    features: &[String],
    offline: bool,
) -> Result<ContractCatalog, String> {
    let raw = match idl_path {
        Some(path) => {
            fs::read_to_string(path).map_err(|e| format!("failed to read {path}: {e}"))?
        }
        None => crate::idl::extract_idl_from_crate(dir, crate_name, features, offline)?,
    };
    serde_json::from_str(&raw).map_err(|e| format!("invalid IDL JSON: {e}"))
}

fn write_or_print(output: &str, out_path: Option<&str>) -> Result<(), String> {
    crate::idl::write_idl_output(output, out_path)
}

pub(crate) fn run_schema_args(args: SchemaArgs) -> Result<i32, String> {
    let catalog = load_idl_catalog(
        args.idl.as_deref(),
        args.crate_name.as_deref(),
        &args.dir,
        &args.features,
        args.offline,
    )?;
    let output = match args.format.as_str() {
        "json-schema" => render_json_schema(&catalog).map_err(|e| e.to_string())?,
        "agent-tools" => render_agent_tools_json(&catalog).map_err(|e| e.to_string())?,
        "typescript" | "ts" => render_typescript(&catalog).map_err(|e| e.to_string())?,
        "typescript-client" | "ts-client" => {
            render_typescript_client(&catalog).map_err(|e| e.to_string())?
        }
        other => return Err(format!("unknown format `{other}`")),
    };
    write_or_print(&output, args.out.as_deref())?;
    Ok(0)
}

pub(crate) fn run_typescript_args(args: TypescriptArgs) -> Result<i32, String> {
    let catalog = load_idl_catalog(
        args.idl.as_deref(),
        args.crate_name.as_deref(),
        &args.dir,
        &args.features,
        args.offline,
    )?;
    let output = if args.client {
        let opts = TypeScriptClientOptions {
            types_import: args.types_import,
            runtime_import: args.runtime_import,
            ..Default::default()
        };
        render_typescript_client_with(&catalog, &opts).map_err(|e| e.to_string())?
    } else {
        render_typescript(&catalog).map_err(|e| e.to_string())?
    };
    write_or_print(&output, args.out.as_deref())?;
    Ok(0)
}

pub(crate) fn run_openapi_args(args: OpenapiArgs) -> Result<i32, String> {
    let catalog = load_idl_catalog(
        args.idl.as_deref(),
        args.crate_name.as_deref(),
        &args.dir,
        &args.features,
        args.offline,
    )?;
    let overrides: Option<BTreeMap<String, RouteBinding>> = match args.routes {
        Some(rp) => {
            let rraw = fs::read_to_string(&rp).map_err(|e| format!("failed to read {rp}: {e}"))?;
            Some(serde_json::from_str(&rraw).map_err(|e| format!("invalid routes JSON: {e}"))?)
        }
        None => None,
    };
    let out = render_openapi_json(&catalog, overrides.as_ref()).map_err(|e| e.to_string())?;
    write_or_print(&out, args.out.as_deref())?;
    Ok(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiffReport {
    pub breaking: Vec<String>,
    pub non_breaking: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct DiffOptions {
    pub refine_types: BTreeSet<String>,
}

impl DiffOptions {
    fn is_refined(&self, ty: &str) -> bool {
        let trimmed = ty.trim();
        if self.refine_types.contains(trimmed) {
            return true;
        }
        if !trimmed.contains('<') {
            if let Some(short) = trimmed.rsplit("::").next().map(str::trim) {
                return self.refine_types.contains(short);
            }
        }
        false
    }
}

fn push_refine_types(opts: &mut DiffOptions, raw: &str, flag: &str) -> Result<(), String> {
    let mut added = false;
    for part in raw.split(',') {
        let trimmed = part.trim();
        if !trimmed.is_empty() {
            if trimmed.starts_with('-') {
                return Err(format!("{flag} expects a type name, got flag `{trimmed}`"));
            }
            opts.refine_types.insert(trimmed.to_string());
            added = true;
        }
    }
    if !added {
        return Err(format!("{flag} requires a non-empty type name"));
    }
    Ok(())
}

struct GitWorktreeGuard {
    repo_root: PathBuf,
    wt_dir: PathBuf,
}

impl Drop for GitWorktreeGuard {
    fn drop(&mut self) {
        let git_root = crate::idl::strip_windows_verbatim(&self.repo_root);
        let wt_dir = crate::idl::strip_windows_verbatim(&self.wt_dir);
        let _ = Command::new("git")
            .args(["-C"])
            .arg(&git_root)
            .args(["worktree", "remove", "--force"])
            .arg(&wt_dir)
            .output();
        let _ = fs::remove_dir_all(&self.wt_dir);
        let _ = Command::new("git")
            .args(["-C"])
            .arg(&git_root)
            .args(["worktree", "prune"])
            .output();
    }
}

fn validate_git_ref(raw: &str) -> Result<&str, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("`--against` requires a non-empty git revision".to_string());
    }
    if trimmed.starts_with('-') {
        return Err(format!(
            "`--against` git revision `{trimmed}` must not start with `-`"
        ));
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(format!(
            "`--against` git revision `{trimmed}` must not contain whitespace or control characters"
        ));
    }
    Ok(trimmed)
}

fn git_repo_root(start_dir: &Path) -> Result<PathBuf, String> {
    let git_dir = crate::idl::strip_windows_verbatim(start_dir);
    let out = Command::new("git")
        .arg("-C")
        .arg(&git_dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("failed to invoke git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git rev-parse --show-toplevel` failed in {}: {}",
            start_dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let root_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok(PathBuf::from(root_str))
}

fn diff_against_git(args: &DiffArgs, raw_git_ref: &str) -> Result<(ContractCatalog, ContractCatalog), String> {
    let git_ref = validate_git_ref(raw_git_ref)?;
    if args.files.len() > 1 {
        return Err(
            "when `--against <git-ref>` is set, pass zero files or one tracked IDL file path"
                .to_string(),
        );
    }
    if let Some(idl_file) = args.files.first() {
        let file_path = Path::new(idl_file);
        let new_raw = fs::read_to_string(file_path)
            .map_err(|e| format!("failed to read {}: {e}", file_path.display()))?;
        let new: ContractCatalog =
            serde_json::from_str(&new_raw).map_err(|e| format!("invalid new IDL JSON: {e}"))?;

        let canon_file = fs::canonicalize(file_path)
            .map_err(|e| format!("failed to resolve {}: {e}", file_path.display()))?;
        let parent_dir = canon_file.parent().unwrap_or(&args.dir);
        let repo_root = git_repo_root(parent_dir)?;
        let canon_root = fs::canonicalize(&repo_root).unwrap_or_else(|_| repo_root.clone());
        let rel = canon_file
            .strip_prefix(&canon_root)
            .map_err(|_| {
                format!(
                    "{} is outside git repository {}",
                    canon_file.display(),
                    canon_root.display()
                )
            })?
            .to_string_lossy()
            .replace('\\', "/");

        let spec = format!("{git_ref}:{rel}");
        let git_root = crate::idl::strip_windows_verbatim(&canon_root);
        let out = Command::new("git")
            .arg("-C")
            .arg(&git_root)
            .args(["show", "--end-of-options", &spec])
            .output()
            .map_err(|e| format!("failed to run git show {spec}: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "`git show {spec}` failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let old: ContractCatalog = serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("invalid IDL JSON at `{spec}`: {e}"))?;
        return Ok((old, new));
    }

    let new_raw = crate::idl::extract_idl_from_crate(
        &args.dir,
        args.crate_name.as_deref(),
        &args.features,
        args.offline,
    )?;
    let new: ContractCatalog = serde_json::from_str(&new_raw).map_err(|e| e.to_string())?;

    let canon_dir = fs::canonicalize(&args.dir)
        .map_err(|e| format!("failed to resolve {}: {e}", args.dir.display()))?;
    let repo_root = git_repo_root(&canon_dir)?;
    let canon_root = fs::canonicalize(&repo_root).unwrap_or_else(|_| repo_root.clone());
    let rel_dir = canon_dir
        .strip_prefix(&canon_root)
        .unwrap_or_else(|_| Path::new(""));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = NEXT_WT_ID.fetch_add(1, Ordering::Relaxed);
    let wt_dir = std::env::temp_dir().join(format!(
        "pactum-diff-wt-{}-{}-{}",
        std::process::id(),
        nanos,
        seq
    ));
    let shared_target_dir = canon_root.join("target/pactum-idl-runner");
    let git_root = crate::idl::strip_windows_verbatim(&canon_root);
    let git_wt_dir = crate::idl::strip_windows_verbatim(&wt_dir);
    let _wt_guard = GitWorktreeGuard {
        repo_root: git_root.clone(),
        wt_dir: wt_dir.clone(),
    };
    let out = Command::new("git")
        .arg("-C")
        .arg(&git_root)
        .args(["worktree", "add", "--detach", "--"])
        .arg(&git_wt_dir)
        .arg(git_ref)
        .output()
        .map_err(|e| format!("failed to run git worktree add: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git worktree add --detach` for `{git_ref}` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let old_dir = if rel_dir.as_os_str().is_empty() {
        wt_dir
    } else {
        wt_dir.join(rel_dir)
    };
    let old_raw = crate::idl::extract_idl_from_crate_with_target(
        &old_dir,
        args.crate_name.as_deref(),
        &args.features,
        args.offline,
        Some(&shared_target_dir),
    )?;
    let old: ContractCatalog = serde_json::from_str(&old_raw).map_err(|e| e.to_string())?;
    Ok((old, new))
}

pub(crate) fn run_diff_args(args: DiffArgs) -> Result<i32, String> {
    let mut opts = DiffOptions::default();
    for val in &args.refine {
        push_refine_types(&mut opts, val, "--refine")?;
    }

    let (old, new) = match args.against.as_deref() {
        Some(git_ref) => diff_against_git(&args, git_ref)?,
        None => {
            if args.files.len() != 2 {
                return Err(
                    "usage: cargo pactum diff [--refine <type>]... <old.idl.json> <new.idl.json> (or pass `--against <git-ref>`)"
                        .to_string(),
                );
            }
            let old_raw = fs::read_to_string(&args.files[0])
                .map_err(|e| format!("failed to read {}: {e}", args.files[0]))?;
            let new_raw = fs::read_to_string(&args.files[1])
                .map_err(|e| format!("failed to read {}: {e}", args.files[1]))?;
            let old: ContractCatalog = serde_json::from_str(&old_raw).map_err(|e| e.to_string())?;
            let new: ContractCatalog = serde_json::from_str(&new_raw).map_err(|e| e.to_string())?;
            (old, new)
        }
    };

    let report = diff_catalogs_with(&old, &new, &opts);
    for msg in &report.non_breaking {
        println!("NON-BREAKING: {msg}");
    }
    for msg in &report.breaking {
        eprintln!("BREAKING: {msg}");
    }
    if report.breaking.is_empty() {
        if report.non_breaking.is_empty() {
            println!("no contract changes");
        }
        Ok(0)
    } else {
        Ok(1)
    }
}

#[cfg(test)]
pub(crate) fn diff_catalogs(old: &ContractCatalog, new: &ContractCatalog) -> DiffReport {
    diff_catalogs_with(old, new, &DiffOptions::default())
}

pub(crate) fn diff_catalogs_with(
    old: &ContractCatalog,
    new: &ContractCatalog,
    opts: &DiffOptions,
) -> DiffReport {
    let mut breaking = Vec::new();
    let mut non_breaking = Vec::new();

    let old_events: BTreeSet<&str> = old.events.iter().map(String::as_str).collect();
    let new_events: BTreeSet<&str> = new.events.iter().map(String::as_str).collect();
    for ev in old_events.difference(&new_events) {
        breaking.push(format!("event `{ev}` removed"));
    }
    for ev in new_events.difference(&old_events) {
        non_breaking.push(format!("event `{ev}` added"));
    }

    let old_cmds: BTreeMap<_, _> = old.commands.iter().map(|c| (c.name.as_str(), c)).collect();
    let new_cmds: BTreeMap<_, _> = new.commands.iter().map(|c| (c.name.as_str(), c)).collect();
    for (name, old_cmd) in &old_cmds {
        match new_cmds.get(name) {
            None => breaking.push(format!("command `{name}` removed")),
            Some(new_cmd) => {
                if !old_cmd.deprecated && new_cmd.deprecated {
                    non_breaking.push(format!("command `{name}` deprecated"));
                }
                if old_cmd.reply != new_cmd.reply {
                    if is_refined_type(&old_cmd.reply, &new_cmd.reply, opts) {
                        non_breaking.push(format!(
                            "command `{name}` reply refined `{}` -> `{}`",
                            old_cmd.reply, new_cmd.reply
                        ));
                    } else {
                        breaking.push(format!(
                            "command `{name}` reply changed `{}` -> `{}`",
                            old_cmd.reply, new_cmd.reply
                        ));
                    }
                }
                diff_fields(
                    &format!("command `{name}`"),
                    &old_cmd.fields,
                    &new_cmd.fields,
                    opts,
                    &mut breaking,
                    &mut non_breaking,
                );
                diff_constraints(
                    &format!("command `{name}`"),
                    &old_cmd.invariants,
                    &new_cmd.invariants,
                    &mut breaking,
                );
            }
        }
    }
    for name in new_cmds.keys() {
        if !old_cmds.contains_key(name) {
            non_breaking.push(format!("command `{name}` added"));
        }
    }

    let old_models: BTreeMap<_, _> = old.models.iter().map(|m| (m.name.as_str(), m)).collect();
    let new_models: BTreeMap<_, _> = new.models.iter().map(|m| (m.name.as_str(), m)).collect();

    let old_ops: BTreeMap<_, _> = old.operations.iter().map(|o| (o.name.as_str(), o)).collect();
    let new_ops: BTreeMap<_, _> = new.operations.iter().map(|o| (o.name.as_str(), o)).collect();
    for (name, old_op) in &old_ops {
        match new_ops.get(name) {
            None => breaking.push(format!("operation `{name}` removed")),
            Some(new_op) => {
                if !old_op.deprecated && new_op.deprecated {
                    non_breaking.push(format!("operation `{name}` deprecated"));
                }
                if old_op.body != new_op.body {
                    if let (Some(old_b), Some(new_b)) = (&old_op.body, &new_op.body) {
                        if is_refined_type(old_b, new_b, opts) {
                            non_breaking.push(format!(
                                "operation `{name}` body refined `{old_b}` -> `{new_b}`"
                            ));
                        } else {
                            breaking.push(format!(
                                "operation `{name}` body changed `{:?}` -> `{:?}`",
                                old_op.body, new_op.body
                            ));
                        }
                    } else {
                        breaking.push(format!(
                            "operation `{name}` body changed `{:?}` -> `{:?}`",
                            old_op.body, new_op.body
                        ));
                    }
                }
                if old_op.response != new_op.response {
                    if is_refined_type(&old_op.response, &new_op.response, opts) {
                        non_breaking.push(format!(
                            "operation `{name}` response refined `{}` -> `{}`",
                            old_op.response, new_op.response
                        ));
                    } else {
                        breaking.push(format!(
                            "operation `{name}` response changed `{}` -> `{}`",
                            old_op.response, new_op.response
                        ));
                    }
                }
                if old_op.method != new_op.method || old_op.path != new_op.path {
                    breaking.push(format!(
                        "operation `{name}` route changed `{:?} {:?}` -> `{:?} {:?}`",
                        old_op.method, old_op.path, new_op.method, new_op.path
                    ));
                }
                if old_op.status != new_op.status {
                    breaking.push(format!(
                        "operation `{name}` status changed `{:?}` -> `{:?}`",
                        old_op.status, new_op.status
                    ));
                }
                diff_optional_op_model(
                    name,
                    "params",
                    old_op.path_params.as_deref(),
                    new_op.path_params.as_deref(),
                    true,
                    &new_models,
                    opts,
                    &mut breaking,
                    &mut non_breaking,
                );
                diff_optional_op_model(
                    name,
                    "query",
                    old_op.query.as_deref(),
                    new_op.query.as_deref(),
                    false,
                    &new_models,
                    opts,
                    &mut breaking,
                    &mut non_breaking,
                );
                diff_optional_op_model(
                    name,
                    "headers",
                    old_op.headers.as_deref(),
                    new_op.headers.as_deref(),
                    false,
                    &new_models,
                    opts,
                    &mut breaking,
                    &mut non_breaking,
                );
                let old_errs: BTreeSet<u16> = old_op.errors.iter().copied().collect();
                let new_errs: BTreeSet<u16> = new_op.errors.iter().copied().collect();
                for code in new_errs.difference(&old_errs) {
                    non_breaking.push(format!("operation `{name}` error status `{code}` added"));
                }
                for code in old_errs.difference(&new_errs) {
                    non_breaking.push(format!("operation `{name}` error status `{code}` removed"));
                }
            }
        }
    }
    for name in new_ops.keys() {
        if !old_ops.contains_key(name) {
            non_breaking.push(format!("operation `{name}` added"));
        }
    }
    for (name, old_m) in &old_models {
        match new_models.get(name) {
            None => {
                if opts.is_refined(name) {
                    non_breaking.push(format!("refined model `{name}` removed"));
                } else {
                    breaking.push(format!("model `{name}` removed"));
                }
            }
            Some(new_m) => {
                if !old_m.deprecated && new_m.deprecated {
                    non_breaking.push(format!("model `{name}` deprecated"));
                }
                if old_m.kind != new_m.kind {
                    breaking.push(format!("model `{name}` kind changed"));
                } else if old_m.kind == ModelKind::Struct {
                    diff_fields(
                        &format!("model `{name}`"),
                        &old_m.fields,
                        &new_m.fields,
                        opts,
                        &mut breaking,
                        &mut non_breaking,
                    );
                    diff_constraints(
                        &format!("model `{name}`"),
                        &old_m.invariants,
                        &new_m.invariants,
                        &mut breaking,
                    );
                } else if old_m.kind == ModelKind::Newtype {
                    if old_m.fields.is_empty() != new_m.fields.is_empty() {
                        breaking.push(format!("model `{name}` newtype payload changed"));
                    }
                    if let (Some(of), Some(nf)) = (old_m.fields.first(), new_m.fields.first()) {
                        if of.optional && !nf.optional {
                            breaking.push(format!("model `{name}` inner payload became required"));
                        }
                        if !of.deprecated && nf.deprecated && !(!old_m.deprecated && new_m.deprecated)
                        {
                            non_breaking.push(format!("model `{name}` deprecated"));
                        }
                        if of.type_name != nf.type_name {
                            if is_refined_type(&of.type_name, &nf.type_name, opts) {
                                non_breaking.push(format!(
                                    "model `{name}` inner type refined `{}` -> `{}`",
                                    of.type_name, nf.type_name
                                ));
                            } else {
                                breaking.push(format!(
                                    "model `{name}` inner type changed `{}` -> `{}`",
                                    of.type_name, nf.type_name
                                ));
                            }
                        }
                        diff_field_subschemas(&format!("model `{name}`"), of, nf, &mut breaking);
                        diff_invariants(
                            &format!("model `{name}`"),
                            &of.invariants,
                            &nf.invariants,
                            &mut breaking,
                        );
                    }
                    diff_constraints(
                        &format!("model `{name}`"),
                        &old_m.invariants,
                        &new_m.invariants,
                        &mut breaking,
                    );
                } else {
                    if old_m.untagged != new_m.untagged {
                        breaking.push(format!(
                            "model `{name}` untagged representation changed `{}` -> `{}`",
                            old_m.untagged, new_m.untagged
                        ));
                    }
                    if old_m.tag != new_m.tag {
                        breaking.push(format!(
                            "model `{name}` tag changed `{:?}` -> `{:?}`",
                            old_m.tag, new_m.tag
                        ));
                    }
                    if old_m.content != new_m.content {
                        breaking.push(format!(
                            "model `{name}` content changed `{:?}` -> `{:?}`",
                            old_m.content, new_m.content
                        ));
                    }
                    if old_m.kind == ModelKind::Enum {
                        diff_enum_variants(
                            name,
                            old_m,
                            new_m,
                            opts,
                            &mut breaking,
                            &mut non_breaking,
                        );
                    }
                }
            }
        }
    }
    for name in new_models.keys() {
        if !old_models.contains_key(name) {
            non_breaking.push(format!("model `{name}` added"));
        }
    }

    DiffReport {
        breaking,
        non_breaking,
    }
}

fn diff_enum_variants(
    model_name: &str,
    old_m: &ModelSchema,
    new_m: &ModelSchema,
    opts: &DiffOptions,
    breaking: &mut Vec<String>,
    non_breaking: &mut Vec<String>,
) {
    let old_v: BTreeMap<_, _> = old_m.variants.iter().map(|v| (v.name.as_str(), v)).collect();
    let new_v: BTreeMap<_, _> = new_m.variants.iter().map(|v| (v.name.as_str(), v)).collect();
    for (vname, ov) in &old_v {
        match new_v.get(vname) {
            None => breaking.push(format!("model `{model_name}` variant `{vname}` removed")),
            Some(nv) => {
                if !ov.deprecated && nv.deprecated {
                    non_breaking.push(format!(
                        "model `{model_name}` variant `{vname}` deprecated"
                    ));
                }
                if ov.tuple != nv.tuple {
                    breaking.push(format!(
                        "model `{model_name}.{vname}` representation changed (tuple `{}` -> `{}`)",
                        ov.tuple, nv.tuple
                    ));
                }
                diff_fields(
                    &format!("model `{model_name}.{vname}`"),
                    &ov.fields,
                    &nv.fields,
                    opts,
                    breaking,
                    non_breaking,
                );
                diff_constraints(
                    &format!("model `{model_name}.{vname}`"),
                    &ov.invariants,
                    &nv.invariants,
                    breaking,
                );
            }
        }
    }
    for vname in new_v.keys() {
        if !old_v.contains_key(vname) {
            non_breaking.push(format!("model `{model_name}` variant `{vname}` added"));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn diff_optional_op_model(
    op_name: &str,
    slot: &str,
    old_ty: Option<&str>,
    new_ty: Option<&str>,
    removal_is_breaking: bool,
    new_models: &BTreeMap<&str, &ModelSchema>,
    opts: &DiffOptions,
    breaking: &mut Vec<String>,
    non_breaking: &mut Vec<String>,
) {
    match (old_ty, new_ty) {
        (None, None) => {}
        (Some(o), Some(n)) => {
            if o != n {
                if is_refined_type(o, n, opts) {
                    non_breaking.push(format!("operation `{op_name}` {slot} refined `{o}` -> `{n}`"));
                } else {
                    breaking.push(format!("operation `{op_name}` {slot} changed `{o}` -> `{n}`"));
                }
            }
        }
        (None, Some(n)) => {
            let has_required = new_models
                .get(n)
                .map(|m| m.kind != ModelKind::Struct || m.fields.iter().any(|f| !f.optional))
                .unwrap_or(true);
            if has_required {
                breaking.push(format!(
                    "operation `{op_name}` added required {slot} model `{n}`"
                ));
            } else {
                non_breaking.push(format!(
                    "operation `{op_name}` added optional {slot} model `{n}`"
                ));
            }
        }
        (Some(o), None) => {
            if removal_is_breaking {
                breaking.push(format!("operation `{op_name}` removed {slot} model `{o}`"));
            } else {
                non_breaking.push(format!("operation `{op_name}` removed {slot} model `{o}`"));
            }
        }
    }
}

const OPTION_WRAPPERS: &[&str] = &["Option", "core::option::Option", "std::option::Option"];
const SEQ_WRAPPERS: &[&str] = &[
    "Vec",
    "std::vec::Vec",
    "alloc::vec::Vec",
    "VecDeque",
    "std::collections::VecDeque",
    "alloc::collections::VecDeque",
    "HashSet",
    "std::collections::HashSet",
    "BTreeSet",
    "std::collections::BTreeSet",
    "alloc::collections::BTreeSet",
    "IndexSet",
    "indexmap::IndexSet",
];
const PTR_WRAPPERS: &[&str] = &[
    "Box",
    "std::boxed::Box",
    "alloc::boxed::Box",
    "Arc",
    "std::sync::Arc",
    "alloc::sync::Arc",
    "Rc",
    "std::rc::Rc",
    "alloc::rc::Rc",
];
const MAP_WRAPPERS: &[&str] = &[
    "BTreeMap",
    "std::collections::BTreeMap",
    "alloc::collections::BTreeMap",
    "HashMap",
    "std::collections::HashMap",
    "IndexMap",
    "indexmap::IndexMap",
];

fn strip_generic_wrapper<'a>(ty: &'a str, names: &[&str]) -> Option<&'a str> {
    let trimmed = ty.trim();
    let open = trimmed.find('<')?;
    if !trimmed.ends_with('>') {
        return None;
    }
    let head = trimmed[..open].trim().trim_start_matches("::");
    if !names.contains(&head) {
        return None;
    }
    let inner = &trimmed[open + 1..trimmed.len() - 1];
    let mut depth = 1usize;
    for ch in inner.chars() {
        match ch {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return None;
                }
            }
            _ => {}
        }
    }
    if depth != 1 {
        return None;
    }
    Some(inner.trim())
}

fn split_top_level_comma(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth_angle = 0usize;
    let mut depth_paren = 0usize;
    let mut depth_bracket = 0usize;
    let mut start = 0usize;
    for (idx, ch) in input.char_indices() {
        match ch {
            '<' => depth_angle += 1,
            '>' => depth_angle = depth_angle.saturating_sub(1),
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => depth_bracket += 1,
            ']' => depth_bracket = depth_bracket.saturating_sub(1),
            ',' if depth_angle == 0 && depth_paren == 0 && depth_bracket == 0 => {
                parts.push(input[start..idx].trim());
                start = idx + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(input[start..].trim());
    parts
}

fn is_shape_wrapper(ty: &str) -> bool {
    strip_generic_wrapper(ty, OPTION_WRAPPERS).is_some()
        || strip_generic_wrapper(ty, SEQ_WRAPPERS).is_some()
        || strip_generic_wrapper(ty, MAP_WRAPPERS).is_some()
        || ty.starts_with('[')
        || ty.starts_with('(')
}

fn is_refined_type(old_ty: &str, new_ty: &str, opts: &DiffOptions) -> bool {
    let old_ty = old_ty.trim();
    let new_ty = new_ty.trim();
    if new_ty.is_empty() {
        return false;
    }
    if opts.is_refined(old_ty) {
        return !is_shape_wrapper(new_ty);
    }
    for group in [OPTION_WRAPPERS, SEQ_WRAPPERS, PTR_WRAPPERS] {
        if let (Some(o_inner), Some(n_inner)) = (
            strip_generic_wrapper(old_ty, group),
            strip_generic_wrapper(new_ty, group),
        ) {
            let o_elem = split_top_level_comma(o_inner)
                .into_iter()
                .find(|s| !s.is_empty());
            let n_elem = split_top_level_comma(n_inner)
                .into_iter()
                .find(|s| !s.is_empty());
            if let (Some(oe), Some(ne)) = (o_elem, n_elem) {
                return is_refined_type(oe, ne, opts);
            }
        }
    }
    if let (Some(o_inner), Some(n_inner)) = (
        strip_generic_wrapper(old_ty, MAP_WRAPPERS),
        strip_generic_wrapper(new_ty, MAP_WRAPPERS),
    ) {
        let o_parts = split_top_level_comma(o_inner);
        let n_parts = split_top_level_comma(n_inner);
        if o_parts.len() >= 2 && n_parts.len() >= 2 && o_parts[0] == n_parts[0] {
            return is_refined_type(o_parts[1], n_parts[1], opts);
        }
    }
    false
}

fn diff_fields(
    scope: &str,
    old_fields: &[FieldSchema],
    new_fields: &[FieldSchema],
    opts: &DiffOptions,
    breaking: &mut Vec<String>,
    non_breaking: &mut Vec<String>,
) {
    let old_map: BTreeMap<_, _> = old_fields.iter().map(|f| (f.name.as_str(), f)).collect();
    let new_map: BTreeMap<_, _> = new_fields.iter().map(|f| (f.name.as_str(), f)).collect();
    for (fname, of) in &old_map {
        match new_map.get(fname) {
            None => breaking.push(format!("{scope} field `{fname}` removed")),
            Some(nf) => {
                if of.type_name != nf.type_name {
                    if is_refined_type(&of.type_name, &nf.type_name, opts) {
                        non_breaking.push(format!(
                            "{scope} field `{fname}` type refined `{}` -> `{}`",
                            of.type_name, nf.type_name
                        ));
                    } else {
                        breaking.push(format!(
                            "{scope} field `{fname}` type changed `{}` -> `{}`",
                            of.type_name, nf.type_name
                        ));
                    }
                }
                if of.optional && !nf.optional {
                    breaking.push(format!("{scope} field `{fname}` became required"));
                } else if !of.optional && nf.optional {
                    non_breaking.push(format!("{scope} field `{fname}` became optional"));
                }
                if of.flatten != nf.flatten {
                    breaking.push(format!(
                        "{scope} field `{fname}` flatten changed `{}` -> `{}`",
                        of.flatten, nf.flatten
                    ));
                }
                if !of.deprecated && nf.deprecated {
                    non_breaking.push(format!("{scope} field `{fname}` deprecated"));
                }
                let field_scope = format!("{scope}.{fname}");
                diff_invariants(&field_scope, &of.invariants, &nf.invariants, breaking);
                diff_field_subschemas(&field_scope, of, nf, breaking);
            }
        }
    }
    for (fname, nf) in &new_map {
        if !old_map.contains_key(fname) {
            if nf.optional {
                non_breaking.push(format!("{scope} optional field `{fname}` added"));
            } else {
                breaking.push(format!("{scope} required field `{fname}` added"));
            }
        }
    }
}

fn diff_field_subschemas(
    scope: &str,
    old_f: &FieldSchema,
    new_f: &FieldSchema,
    breaking: &mut Vec<String>,
) {
    for (suffix, old_sub, new_sub) in [
        ("[]", old_f.items.as_deref(), new_f.items.as_deref()),
        ("<key>", old_f.map_keys.as_deref(), new_f.map_keys.as_deref()),
        (
            "<value>",
            old_f.map_values.as_deref(),
            new_f.map_values.as_deref(),
        ),
    ] {
        let sub_scope = format!("{scope}{suffix}");
        match (old_sub, new_sub) {
            (Some(os), Some(ns)) => {
                diff_invariants(&sub_scope, &os.invariants, &ns.invariants, breaking);
                diff_field_subschemas(&sub_scope, os, ns, breaking);
            }
            (None, Some(ns)) => {
                diff_invariants(&sub_scope, &[], &ns.invariants, breaking);
                if let Some(items) = ns.items.as_deref() {
                    diff_invariants(&format!("{sub_scope}[]"), &[], &items.invariants, breaking);
                }
            }
            _ => {}
        }
    }
}

fn diff_constraints(
    scope: &str,
    old_inv: &[InvariantSpec],
    new_inv: &[InvariantSpec],
    breaking: &mut Vec<String>,
) {
    for ni in new_inv {
        if (ni.kind == "constraint" || ni.kind == "async_constraint")
            && !old_inv.iter().any(|oi| {
                oi.kind == ni.kind
                    && oi.code == ni.code
                    && oi.detail == ni.detail
                    && oi.scope == ni.scope
            })
        {
            breaking.push(format!(
                "{scope} added or changed constraint `{}` ({})",
                ni.code, ni.detail
            ));
        }
    }
}

fn parse_unit(detail: &str) -> Option<&str> {
    for part in detail.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            if k == "unit" {
                return Some(v);
            }
        }
    }
    None
}

fn diff_invariants(
    scope: &str,
    old_inv: &[InvariantSpec],
    new_inv: &[InvariantSpec],
    breaking: &mut Vec<String>,
) {
    for ni in new_inv {
        match ni.kind.as_str() {
            "string_max" | "list_max" => {
                let new_max =
                    parse_bound(&ni.detail, "max").or_else(|| ni.detail.parse::<f64>().ok());
                let old_entry = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind && oi.scope == ni.scope);
                let old_max = old_entry.and_then(|oi| {
                    parse_bound(&oi.detail, "max").or_else(|| oi.detail.parse::<f64>().ok())
                });
                if let (Some(om), Some(nm)) = (old_max, new_max) {
                    if nm < om {
                        breaking.push(format!("{scope} tightened {} `{om}` -> `{nm}`", ni.code));
                    } else if ni.kind == "string_max" {
                        if let Some(oe) = old_entry {
                            let ou = parse_unit(&oe.detail).unwrap_or("chars");
                            let nu = parse_unit(&ni.detail).unwrap_or("chars");
                            if ou != nu {
                                breaking.push(format!(
                                    "{scope} changed {} unit `{ou}` -> `{nu}`",
                                    ni.code
                                ));
                            }
                        }
                    }
                } else if old_max.is_none() && new_max.is_some() {
                    breaking.push(format!("{scope} added max bound {}", ni.code));
                }
            }
            "string_min" | "list_min" => {
                let new_min =
                    parse_bound(&ni.detail, "min").or_else(|| ni.detail.parse::<f64>().ok());
                let old_entry = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind && oi.scope == ni.scope);
                let old_min = old_entry.and_then(|oi| {
                    parse_bound(&oi.detail, "min").or_else(|| oi.detail.parse::<f64>().ok())
                });
                if let (Some(om), Some(nm)) = (old_min, new_min) {
                    if nm > om {
                        breaking.push(format!("{scope} tightened {} `{om}` -> `{nm}`", ni.code));
                    } else if ni.kind == "string_min" {
                        if let Some(oe) = old_entry {
                            let ou = parse_unit(&oe.detail).unwrap_or("chars");
                            let nu = parse_unit(&ni.detail).unwrap_or("chars");
                            if ou != nu {
                                breaking.push(format!(
                                    "{scope} changed {} unit `{ou}` -> `{nu}`",
                                    ni.code
                                ));
                            }
                        }
                    }
                } else if old_min.is_none() && new_min.is_some() {
                    breaking.push(format!("{scope} added min bound {}", ni.code));
                }
            }
            "number_max" | "timestamp_max" => {
                let new_max = ni.detail.parse::<f64>().ok();
                let old_max = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind && oi.scope == ni.scope)
                    .and_then(|oi| oi.detail.parse::<f64>().ok());
                if let (Some(om), Some(nm)) = (old_max, new_max) {
                    if nm < om {
                        breaking.push(format!("{scope} tightened max `{om}` -> `{nm}`"));
                    }
                } else if old_max.is_none() && new_max.is_some() {
                    breaking.push(format!("{scope} added max bound {}", ni.code));
                }
            }
            "number_min" | "timestamp_min" => {
                let new_min = ni.detail.parse::<f64>().ok();
                let old_min = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind && oi.scope == ni.scope)
                    .and_then(|oi| oi.detail.parse::<f64>().ok());
                if let (Some(om), Some(nm)) = (old_min, new_min) {
                    if nm > om {
                        breaking.push(format!("{scope} tightened min `{om}` -> `{nm}`"));
                    }
                } else if old_min.is_none() && new_min.is_some() {
                    breaking.push(format!("{scope} added min bound {}", ni.code));
                }
            }
            "number_lt" => {
                let new_lt = ni.detail.parse::<f64>().ok();
                let old_lt = old_inv
                    .iter()
                    .find(|oi| oi.kind == "number_lt" && oi.scope == ni.scope)
                    .and_then(|oi| oi.detail.parse::<f64>().ok());
                if let (Some(ol), Some(nl)) = (old_lt, new_lt) {
                    if nl < ol {
                        breaking.push(format!("{scope} tightened lt `{ol}` -> `{nl}`"));
                    }
                } else if old_lt.is_none() && new_lt.is_some() {
                    breaking.push(format!("{scope} added exclusive upper bound {}", ni.code));
                }
            }
            "number_gt" => {
                let new_gt = ni.detail.parse::<f64>().ok();
                let old_gt = old_inv
                    .iter()
                    .find(|oi| oi.kind == "number_gt" && oi.scope == ni.scope)
                    .and_then(|oi| oi.detail.parse::<f64>().ok());
                if let (Some(og), Some(ng)) = (old_gt, new_gt) {
                    if ng > og {
                        breaking.push(format!("{scope} tightened gt `{og}` -> `{ng}`"));
                    }
                } else if old_gt.is_none() && new_gt.is_some() {
                    breaking.push(format!("{scope} added exclusive lower bound {}", ni.code));
                }
            }
            "one_of" => {
                if let Some(old_one) = old_inv
                    .iter()
                    .find(|oi| oi.kind == "one_of" && oi.scope == ni.scope)
                {
                    if let (Ok(ov), Ok(nv)) = (
                        serde_json::from_str::<Vec<String>>(&old_one.detail),
                        serde_json::from_str::<Vec<String>>(&ni.detail),
                    ) {
                        for item in ov {
                            if !nv.contains(&item) {
                                breaking.push(format!("{scope} removed one_of option `{item}`"));
                            }
                        }
                    }
                } else {
                    breaking.push(format!("{scope} added one_of constraint {}", ni.code));
                }
            }
            "charset" => {
                if let Some(old_cs) = old_inv
                    .iter()
                    .find(|oi| oi.kind == "charset" && oi.scope == ni.scope)
                {
                    if old_cs.detail.chars().any(|c| !ni.detail.contains(c)) {
                        breaking.push(format!("{scope} tightened charset {}", ni.code));
                    }
                } else {
                    breaking.push(format!("{scope} added charset constraint {}", ni.code));
                }
            }
            "starts_with" => {
                if let Some(old_sw) = old_inv
                    .iter()
                    .find(|oi| oi.kind == "starts_with" && oi.scope == ni.scope)
                {
                    if !old_sw.detail.starts_with(&ni.detail) {
                        breaking.push(format!("{scope} tightened starts_with {}", ni.code));
                    }
                } else {
                    breaking.push(format!("{scope} added starts_with constraint {}", ni.code));
                }
            }
            "ends_with" => {
                if let Some(old_ew) = old_inv
                    .iter()
                    .find(|oi| oi.kind == "ends_with" && oi.scope == ni.scope)
                {
                    if !old_ew.detail.ends_with(&ni.detail) {
                        breaking.push(format!("{scope} tightened ends_with {}", ni.code));
                    }
                } else {
                    breaking.push(format!("{scope} added ends_with constraint {}", ni.code));
                }
            }
            "url" => {
                let had_url_or_stricter = old_inv.iter().any(|oi| {
                    (oi.kind == "url" || oi.kind == "https_url") && oi.scope == ni.scope
                });
                if !had_url_or_stricter {
                    breaking.push(format!("{scope} added check `url` ({})", ni.code));
                }
            }
            "ip" => {
                let had_ip_or_stricter = old_inv.iter().any(|oi| {
                    matches!(oi.kind.as_str(), "ip" | "ipv4" | "ipv6") && oi.scope == ni.scope
                });
                if !had_ip_or_stricter {
                    breaking.push(format!("{scope} added check `ip` ({})", ni.code));
                }
            }
            "constraint" | "async_constraint" => {}
            other => {
                let matched = old_inv.iter().any(|oi| {
                    oi.kind == other && oi.detail == ni.detail && oi.scope == ni.scope
                });
                if !matched {
                    breaking.push(format!("{scope} added or changed check `{other}` ({})", ni.code));
                }
            }
        }
    }
}

fn parse_bound(detail: &str, key: &str) -> Option<f64> {
    for part in detail.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            if k == key {
                return v.parse().ok();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use pactum_annotations::{CommandSpec, ModelSchema};
    use pactum_core::OperationSpec;

    #[test]
    fn diff_detects_breaking_and_non_breaking() {
        let field_a = FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: "title".into(),
            type_name: "String".into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![InvariantSpec {
                code: "STRING_TOO_LONG".into(),
                field: Some("title".into()),
                kind: "string_max".into(),
                detail: "max=200;unit=chars".into(),
                scope: None,
            }],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let old = ContractCatalog::new("app", "0.1.0")
            .with_commands(vec![CommandSpec {
                doc: None,
                deprecated: false,
                name: "create".into(),
                reply: "OkView".into(),
                fields: vec![field_a.clone()],
                invariants: vec![],
            }])
            .with_operations(vec![
                OperationSpec::new("list_items", None, "ItemList")
                    .with_route("GET", "/items", Some(200)),
            ])
            .with_models(vec![ModelSchema::struct_model("Item", vec![field_a.clone()])]);

        let mut tighter = field_a;
        tighter.invariants[0].detail = "max=100;unit=chars".into();
        let new = ContractCatalog::new("app", "0.2.0")
            .with_commands(vec![CommandSpec {
                doc: None,
                deprecated: false,
                name: "create".into(),
                reply: "OkView".into(),
                fields: vec![tighter.clone()],
                invariants: vec![],
            }])
            .with_operations(vec![
                OperationSpec::new("list_items", None, "ItemList")
                    .with_route("GET", "/items", Some(200)),
                OperationSpec::new("get_item", None, "ItemView")
                    .with_route("GET", "/items/{id}", Some(200)),
            ])
            .with_events(vec!["itemCreated".into()])
            .with_models(vec![ModelSchema::struct_model("Item", vec![tighter])]);

        let report = diff_catalogs(&old, &new);
        assert_eq!(report.breaking.len(), 2);
        assert!(report.non_breaking.iter().any(|m| m.contains("get_item")));
        assert!(report.non_breaking.iter().any(|m| m.contains("itemCreated")));
    }

    #[test]
    fn cli_renders_typescript_and_writes_out_file() {
        let dir = std::env::temp_dir().join(format!("pactum-cli-ts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let idl_path = dir.join("app.idl.json");
        let ts_out_1 = dir.join("nested/contract-1.d.ts");
        let ts_out_2 = dir.join("nested/contract-2.d.ts");

        let catalog = ContractCatalog::new("cli-ts", "0.2.0")
            .with_operations(vec![
                OperationSpec::new("health", None, "OkView").with_route("GET", "/health", Some(200)),
            ])
            .with_models(vec![ModelSchema::struct_model(
                "OkView",
                vec![FieldSchema {
                    doc: None,
                    deprecated: false,
                    flatten: false,
                    name: "ok".into(),
                    type_name: "bool".into(),
                    optional: false,
                    ts_type: None,
                    normalizers: vec![],
                    invariants: vec![],
                    items: None,
                    map_keys: None,
                    map_values: None,
                }],
            )]);
        fs::write(&idl_path, serde_json::to_string_pretty(&catalog).unwrap()).unwrap();

        let rc1 = run_typescript_args(TypescriptArgs {
            idl: Some(idl_path.to_str().unwrap().to_string()),
            crate_name: None,
            dir: PathBuf::from("."),
            features: vec![],
            offline: false,
            client: false,
            types_import: None,
            runtime_import: None,
            out: Some(ts_out_1.to_str().unwrap().to_string()),
        })
        .unwrap();
        assert_eq!(rc1, 0);

        let rc2 = run_schema_args(SchemaArgs {
            idl: Some(idl_path.to_str().unwrap().to_string()),
            format: "typescript".to_string(),
            crate_name: None,
            dir: PathBuf::from("."),
            features: vec![],
            offline: false,
            out: Some(ts_out_2.to_str().unwrap().to_string()),
        })
        .unwrap();
        assert_eq!(rc2, 0);

        let body_1 = fs::read_to_string(&ts_out_1).unwrap();
        let body_2 = fs::read_to_string(&ts_out_2).unwrap();
        assert_eq!(body_1, body_2);
        assert!(body_1.contains("export type OkView = {\n  ok: boolean;\n};"));
        assert!(body_1.contains("export type ContractOperations = {"));
        assert!(body_1.contains("export type ContractEndpointName = \"health\";"));

        let client_out_1 = dir.join("nested/client-1.ts");
        let client_out_2 = dir.join("nested/client-2.ts");
        let client_out_3 = dir.join("nested/client-3.ts");
        assert_eq!(
            run_typescript_args(TypescriptArgs {
                idl: Some(idl_path.to_str().unwrap().to_string()),
                crate_name: None,
                dir: PathBuf::from("."),
                features: vec![],
                offline: false,
                client: true,
                types_import: None,
                runtime_import: None,
                out: Some(client_out_1.to_str().unwrap().to_string()),
            })
            .unwrap(),
            0
        );
        assert_eq!(
            run_schema_args(SchemaArgs {
                idl: Some(idl_path.to_str().unwrap().to_string()),
                format: "typescript-client".to_string(),
                crate_name: None,
                dir: PathBuf::from("."),
                features: vec![],
                offline: false,
                out: Some(client_out_2.to_str().unwrap().to_string()),
            })
            .unwrap(),
            0
        );
        assert_eq!(
            run_typescript_args(TypescriptArgs {
                idl: Some(idl_path.to_str().unwrap().to_string()),
                crate_name: None,
                dir: PathBuf::from("."),
                features: vec![],
                offline: false,
                client: true,
                types_import: Some("./types.ts".to_string()),
                runtime_import: Some("./vendor/pactum-client".to_string()),
                out: Some(client_out_3.to_str().unwrap().to_string()),
            })
            .unwrap(),
            0
        );

        let client_1 = fs::read_to_string(&client_out_1).unwrap();
        let client_2 = fs::read_to_string(&client_out_2).unwrap();
        let client_3 = fs::read_to_string(&client_out_3).unwrap();
        assert_eq!(client_1, client_2);
        assert!(client_1.contains("} from \"pactum-client\";"));
        assert!(client_1.contains("export { createFetchTransport, PactumHttpError } from \"pactum-client\";"));
        assert!(client_1.contains("return bindHttpClient<RequestOptions, ContractRouteName, ContractClient<RequestOptions>>(options, __PACTUM_HTTP_METHODS);"));
        assert!(client_1.contains("  health(init?: RequestOptions): Promise<OkView>;"));
        assert!(client_3.contains("} from \"./vendor/pactum-client\";"));
        assert!(client_3.contains("import type { OkView } from \"./types.ts\";"));
        assert!(!client_3.contains("export type OkView = {"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_detects_enum_tagging_and_tuple_changes_as_breaking() {
        use pactum_annotations::VariantSchema;

        let make_enum = |tag: Option<&str>, content: Option<&str>, untagged: bool, tuple: bool| {
            ModelSchema {
                name: "Event".into(),
                kind: ModelKind::Enum,
                tag: tag.map(str::to_string),
                content: content.map(str::to_string),
                untagged,
                ts_type: None,
                doc: None,
                deprecated: false,
                fields: vec![],
                invariants: vec![],
                variants: vec![VariantSchema {
                    doc: None,
                    deprecated: false,
                    name: "Ping".into(),
                    fields: vec![FieldSchema {
                        doc: None,
                        deprecated: false,
                        flatten: false,
                        name: "value".into(),
                        type_name: "String".into(),
                        optional: false,
                        ts_type: None,
                        normalizers: vec![],
                        invariants: vec![],
                        items: None,
                        map_keys: None,
                        map_values: None,
                    }],
                    tuple,
                    invariants: vec![],
                }],
                commands: vec![],
            }
        };

        let old = ContractCatalog::new("app", "0.1.0")
            .with_models(vec![make_enum(Some("type"), None, false, false)]);
        let new = ContractCatalog::new("app", "0.2.0").with_models(vec![make_enum(
            Some("kind"),
            Some("data"),
            true,
            true,
        )]);

        let report = diff_catalogs(&old, &new);
        assert!(report
            .breaking
            .iter()
            .any(|m| m.contains("untagged representation changed")));
        assert!(report.breaking.iter().any(|m| m.contains("tag changed")));
        assert!(report.breaking.iter().any(|m| m.contains("content changed")));
        assert!(report.breaking.iter().any(|m| m.contains("tuple")));
    }

    #[test]
    fn diff_refine_allows_migrating_named_placeholder_types_and_still_rejects_unrelated_breaks() {
        let field = |name: &str, ty: &str| FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: name.into(),
            type_name: ty.into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };

        let old = ContractCatalog::new("app", "0.1.0")
            .with_commands(vec![
                CommandSpec {
                    doc: None,
                    deprecated: false,
                    name: "account.rename".into(),
                    reply: "LiveJsonReply".into(),
                    fields: vec![field("name", "String")],
                    invariants: vec![],
                },
                CommandSpec {
                    doc: None,
                    deprecated: false,
                    name: "ping".into(),
                    reply: "OkReply".into(),
                    fields: vec![],
                    invariants: vec![],
                },
            ])
            .with_operations(vec![
                OperationSpec::new("get_item", Some("LiveJsonBody".into()), "LiveJsonReply")
                    .with_route("POST", "/items", Some(200)),
            ])
            .with_models(vec![
                ModelSchema::struct_model("LiveJsonReply", vec![field("value", "String")]),
                ModelSchema::struct_model("LiveJsonBody", vec![field("raw", "String")]),
                ModelSchema::struct_model(
                    "Holder",
                    vec![
                        field("payload", "LiveJsonReply"),
                        field("optPayload", "Option<LiveJsonReply>"),
                        field("tag", "String"),
                    ],
                ),
            ]);

        let new_clean = ContractCatalog::new("app", "0.2.0")
            .with_commands(vec![
                CommandSpec {
                    doc: None,
                    deprecated: false,
                    name: "account.rename".into(),
                    reply: "AccountReply".into(),
                    fields: vec![field("name", "String")],
                    invariants: vec![],
                },
                CommandSpec {
                    doc: None,
                    deprecated: false,
                    name: "ping".into(),
                    reply: "OkReply".into(),
                    fields: vec![],
                    invariants: vec![],
                },
            ])
            .with_operations(vec![
                OperationSpec::new("get_item", Some("CreateItemBody".into()), "ItemView")
                    .with_route("POST", "/items", Some(200)),
            ])
            .with_models(vec![
                ModelSchema::struct_model("AccountReply", vec![field("name", "String")]),
                ModelSchema::struct_model("ItemView", vec![field("id", "String")]),
                ModelSchema::struct_model(
                    "Holder",
                    vec![
                        field("payload", "TypedPayload"),
                        field("optPayload", "Option<TypedPayload>"),
                        field("tag", "String"),
                    ],
                ),
            ]);

        // Without --refine, all of those changes are breaking.
        let unrefined = diff_catalogs(&old, &new_clean);
        assert_eq!(unrefined.breaking.len(), 7);

        let dir = std::env::temp_dir().join(format!("pactum-cli-diff-refine-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let old_path = dir.join("old.idl.json");
        let new_path = dir.join("new.idl.json");
        fs::write(&old_path, serde_json::to_string_pretty(&old).unwrap()).unwrap();
        fs::write(&new_path, serde_json::to_string_pretty(&new_clean).unwrap()).unwrap();

        assert_eq!(
            run_diff_args(DiffArgs {
                refine: vec![],
                against: None,
                crate_name: None,
                dir: PathBuf::from("."),
                features: vec![],
                offline: false,
                files: vec![
                    old_path.to_str().unwrap().to_string(),
                    new_path.to_str().unwrap().to_string(),
                ],
            })
            .unwrap(),
            1
        );

        let rc = run_diff_args(DiffArgs {
            refine: vec!["LiveJsonReply".to_string(), "LiveJsonBody".to_string()],
            against: None,
            crate_name: None,
            dir: PathBuf::from("."),
            features: vec![],
            offline: false,
            files: vec![
                old_path.to_str().unwrap().to_string(),
                new_path.to_str().unwrap().to_string(),
            ],
        })
        .unwrap();
        assert_eq!(rc, 0);

        // Even with --refine LiveJsonReply, unrelated breaking changes still fail.
        let mut with_unrelated_break = new_clean.clone();
        with_unrelated_break.commands[1].reply = "DifferentReply".into();
        with_unrelated_break.commands.remove(0);
        with_unrelated_break.models[2].fields[2].type_name = "i64".into();
        let mut opts = DiffOptions::default();
        opts.refine_types.insert("LiveJsonReply".into());
        opts.refine_types.insert("LiveJsonBody".into());
        let mixed = diff_catalogs_with(&old, &with_unrelated_break, &opts);
        assert!(mixed
            .breaking
            .iter()
            .any(|m| m.contains("command `account.rename` removed")));
        assert!(mixed
            .breaking
            .iter()
            .any(|m| m.contains("command `ping` reply changed")));
        assert!(mixed
            .breaking
            .iter()
            .any(|m| m.contains("model `Holder` field `tag` type changed")));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_refine_handles_nested_wrappers_and_rejects_shape_changes() {
        let field = |name: &str, ty: &str| FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: name.into(),
            type_name: ty.into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };

        let old = ContractCatalog::new("app", "0.1.0").with_models(vec![ModelSchema::struct_model(
            "Container",
            vec![
                field("items", "Vec<LiveJsonReply>"),
                field("optItems", "Option<Vec<LiveJsonReply>>"),
                field("mapItems", "BTreeMap<String, LiveJsonReply>"),
                field("boxed", "Box<LiveJsonReply>"),
                field("fqOpt", "::core::option::Option<LiveJsonReply>"),
                field("qualified", "crate::LiveJsonReply"),
            ],
        )]);

        let new_ok =
            ContractCatalog::new("app", "0.2.0").with_models(vec![ModelSchema::struct_model(
                "Container",
                vec![
                    field("items", "Vec<ItemView>"),
                    field("optItems", "Option<Vec<ItemView>>"),
                    field("mapItems", "BTreeMap<String, ItemView>"),
                    field("boxed", "Box<TypedPayload>"),
                    field("fqOpt", "Option<TypedPayload>"),
                    field("qualified", "TypedPayload"),
                ],
            )]);

        let mut opts = DiffOptions::default();
        opts.refine_types.insert("LiveJsonReply".into());
        let ok_report = diff_catalogs_with(&old, &new_ok, &opts);
        assert!(
            ok_report.breaking.is_empty(),
            "unexpected breaking changes: {:?}",
            ok_report.breaking
        );
        assert_eq!(ok_report.non_breaking.len(), 6);

        let old_shape =
            ContractCatalog::new("app", "0.1.0").with_models(vec![ModelSchema::struct_model(
                "ShapeMismatch",
                vec![
                    field("optToScalar", "Option<LiveJsonReply>"),
                    field("vecToScalar", "Vec<LiveJsonReply>"),
                    field("mapKeyChange", "BTreeMap<String, LiveJsonReply>"),
                ],
            )]);
        let new_shape =
            ContractCatalog::new("app", "0.2.0").with_models(vec![ModelSchema::struct_model(
                "ShapeMismatch",
                vec![
                    field("optToScalar", "TypedPayload"),
                    field("vecToScalar", "TypedPayload"),
                    field("mapKeyChange", "BTreeMap<i64, ItemView>"),
                ],
            )]);
        let bad_report = diff_catalogs_with(&old_shape, &new_shape, &opts);
        assert_eq!(bad_report.breaking.len(), 3);
        assert!(bad_report
            .breaking
            .iter()
            .any(|m| m.contains("optToScalar")));
        assert!(bad_report
            .breaking
            .iter()
            .any(|m| m.contains("vecToScalar")));
        assert!(bad_report
            .breaking
            .iter()
            .any(|m| m.contains("mapKeyChange")));
    }

    #[test]
    fn run_diff_cli_flag_parsing_and_help() {
        use clap::Parser;

        let parse_diff = |args: &[&str]| {
            let mut full = vec!["cargo-pactum", "diff"];
            full.extend_from_slice(args);
            crate::Cli::try_parse_from(full)
        };

        let help_err = parse_diff(&["-h"]).unwrap_err();
        assert_eq!(help_err.exit_code(), 0);
        let help_long = parse_diff(&["--help"]).unwrap_err();
        assert_eq!(help_long.exit_code(), 0);

        let err_flag_val = parse_diff(&["--refine", "--bogus", "a.json", "b.json"]).unwrap_err();
        assert_ne!(err_flag_val.exit_code(), 0);

        let err_unknown = parse_diff(&["--bogus", "a.json", "b.json"]).unwrap_err();
        assert_ne!(err_unknown.exit_code(), 0);

        let err_empty = run_diff_args(DiffArgs {
            refine: vec!["".to_string()],
            against: None,
            crate_name: None,
            dir: PathBuf::from("."),
            features: vec![],
            offline: false,
            files: vec!["a.json".to_string(), "b.json".to_string()],
        })
        .unwrap_err();
        assert!(err_empty.contains("non-empty"));

        let err_comma = run_diff_args(DiffArgs {
            refine: vec![",".to_string()],
            against: None,
            crate_name: None,
            dir: PathBuf::from("."),
            features: vec![],
            offline: false,
            files: vec!["a.json".to_string(), "b.json".to_string()],
        })
        .unwrap_err();
        assert!(err_comma.contains("non-empty"));

        let field = |name: &str, ty: &str| FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: name.into(),
            type_name: ty.into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let old = ContractCatalog::new("app", "0.1.0")
            .with_operations(vec![OperationSpec::new(
                "op",
                Some("LiveJsonBody".into()),
                "LiveJsonReply",
            )])
            .with_models(vec![
                ModelSchema::struct_model("LiveJsonBody", vec![field("raw", "String")]),
                ModelSchema::struct_model("LiveJsonReply", vec![field("raw", "String")]),
            ]);
        let new = ContractCatalog::new("app", "0.2.0")
            .with_operations(vec![OperationSpec::new(
                "op",
                Some("TypedBody".into()),
                "TypedReply",
            )])
            .with_models(vec![
                ModelSchema::struct_model("TypedBody", vec![field("id", "String")]),
                ModelSchema::struct_model("TypedReply", vec![field("ok", "bool")]),
            ]);

        let dir = std::env::temp_dir().join(format!("pactum-cli-diff-csv-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let old_path = dir.join("old.idl.json");
        let new_path = dir.join("new.idl.json");
        fs::write(&old_path, serde_json::to_string_pretty(&old).unwrap()).unwrap();
        fs::write(&new_path, serde_json::to_string_pretty(&new).unwrap()).unwrap();

        let cli = parse_diff(&[
            "--refine",
            "LiveJsonReply,LiveJsonBody",
            old_path.to_str().unwrap(),
            new_path.to_str().unwrap(),
        ])
        .unwrap();
        let crate::Command::Diff(diff_args) = cli.command else {
            panic!("expected Diff command");
        };
        let rc = run_diff_args(diff_args).unwrap();
        assert_eq!(rc, 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_handles_operation_params_query_headers_and_errors() {
        let req_field = |name: &str, ty: &str| FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: name.into(),
            type_name: ty.into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let opt_field = |name: &str, ty: &str| FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            optional: true,
            ..req_field(name, ty)
        };

        let old = ContractCatalog::new("shop", "0.1.0")
            .with_operations(vec![OperationSpec::new("get_item", None, "ItemView")
                .with_route("GET", "/items/{id}", Some(200))
                .with_path_params("ItemParams")
                .with_errors(vec![404])])
            .with_models(vec![
                ModelSchema::struct_model("ItemParams", vec![req_field("id", "u64")]),
                ModelSchema::struct_model("ItemView", vec![req_field("id", "u64")]),
            ]);

        let mut new_opt = old.clone();
        new_opt.operations[0] = new_opt.operations[0]
            .clone()
            .with_query("OptionalQuery")
            .with_errors(vec![404, 409]);
        new_opt.models.push(ModelSchema::struct_model(
            "OptionalQuery",
            vec![opt_field("limit", "Option<u32>")],
        ));

        let rep_ok = diff_catalogs(&old, &new_opt);
        assert!(
            rep_ok.breaking.is_empty(),
            "unexpected breaking: {:?}",
            rep_ok.breaking
        );
        assert!(rep_ok.non_breaking.iter().any(|m| m.contains("optional query")));
        assert!(rep_ok.non_breaking.iter().any(|m| m.contains("error status `409` added")));

        let mut new_req = old.clone();
        new_req.operations[0] = new_req.operations[0].clone().with_headers("RequiredHeaders");
        new_req.models.push(ModelSchema::struct_model(
            "RequiredHeaders",
            vec![req_field("x-tenant", "String")],
        ));
        let rep_break = diff_catalogs(&old, &new_req);
        assert!(
            rep_break
                .breaking
                .iter()
                .any(|m| m.contains("added required headers model `RequiredHeaders`")),
            "got: {:?}",
            rep_break.breaking
        );
    }

    #[test]
    fn diff_handles_newtype_flatten_and_deprecation() {
        let field = |name: &str, ty: &str| FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: name.into(),
            type_name: ty.into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let newtype = |inner: &str| {
            let mut m = ModelSchema::struct_model("HostId", vec![field("", inner)]);
            m.kind = ModelKind::Newtype;
            m
        };

        let old = ContractCatalog::new("c", "0.1.0").with_models(vec![
            newtype("String"),
            ModelSchema::struct_model("Wrap", vec![field("meta", "Meta")]),
        ]);

        let mut changed = old.clone();
        changed.models[0] = newtype("u64");
        let rep = diff_catalogs(&old, &changed);
        assert!(
            rep.breaking
                .iter()
                .any(|m| m.contains("model `HostId` inner type changed")),
            "got: {:?}",
            rep.breaking
        );

        let mut flat = old.clone();
        flat.models[1].fields[0].flatten = true;
        let rep = diff_catalogs(&old, &flat);
        assert!(
            rep.breaking.iter().any(|m| m.contains("flatten changed")),
            "got: {:?}",
            rep.breaking
        );

        let mut dep = old.clone();
        dep.models[0].deprecated = true;
        dep.models[1].fields[0].deprecated = true;
        let rep = diff_catalogs(&old, &dep);
        assert!(rep.breaking.is_empty(), "got: {:?}", rep.breaking);
        assert!(rep.non_breaking.iter().any(|m| m == "model `HostId` deprecated"));
        assert!(rep
            .non_breaking
            .iter()
            .any(|m| m.contains("field `meta` deprecated")));

        let mut inner_req = old.clone();
        inner_req.models[0].fields[0].optional = true;
        let mut inner_req_new = old.clone();
        inner_req_new.models[0].fields[0].optional = false;
        let rep = diff_catalogs(&inner_req, &inner_req_new);
        assert!(
            rep.breaking
                .iter()
                .any(|m| m.contains("inner payload became required")),
            "got: {:?}",
            rep.breaking
        );

        let variant = |deprecated: bool| {
            use pactum_annotations::VariantSchema;
            let mut m = ModelSchema::struct_model("Event", vec![]);
            m.kind = ModelKind::Enum;
            m.variants = vec![VariantSchema {
                doc: None,
                deprecated,
                name: "Ping".into(),
                fields: vec![],
                tuple: false,
                invariants: vec![],
            }];
            m
        };
        let old_enum = ContractCatalog::new("c", "0.1.0").with_models(vec![variant(false)]);
        let new_enum = ContractCatalog::new("c", "0.1.0").with_models(vec![variant(true)]);
        let rep = diff_catalogs(&old_enum, &new_enum);
        assert!(rep.breaking.is_empty(), "got: {:?}", rep.breaking);
        assert!(rep
            .non_breaking
            .iter()
            .any(|m| m == "model `Event` variant `Ping` deprecated"));

        let old_ops = ContractCatalog::new("c", "0.1.0")
            .with_operations(vec![OperationSpec::new("get_item", None, "ItemView")]);
        let mut new_ops = old_ops.clone();
        new_ops.operations[0] = new_ops.operations[0].clone().with_deprecated(true);
        let rep = diff_catalogs(&old_ops, &new_ops);
        assert!(rep.breaking.is_empty());
        assert!(rep
            .non_breaking
            .iter()
            .any(|m| m == "operation `get_item` deprecated"));
    }

    #[test]
    fn diff_against_git_ref_compares_tracked_idl_file() {
        let dir = std::env::temp_dir().join(format!("pactum-cli-git-diff-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let git = |args: &[&str]| {
            let out = Command::new("git").arg("-C").arg(&dir).args(args).output().unwrap();
            assert!(
                out.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init"]);
        git(&["config", "user.email", "test@example.com"]);
        git(&["config", "user.name", "Test User"]);
        git(&["config", "commit.gpgsign", "false"]);

        let idl_path = dir.join("contract.idl.json");
        let old = ContractCatalog::new("shop", "0.1.0")
            .with_operations(vec![OperationSpec::new("health", None, "OkView")]);
        fs::write(&idl_path, serde_json::to_string_pretty(&old).unwrap()).unwrap();
        git(&["add", "contract.idl.json"]);
        git(&["commit", "--no-gpg-sign", "-m", "init"]);

        // Non-breaking addition: exit 0
        let new_nonbreaking = ContractCatalog::new("shop", "0.2.0").with_operations(vec![
            OperationSpec::new("health", None, "OkView"),
            OperationSpec::new("ping", None, "OkView"),
        ]);
        fs::write(
            &idl_path,
            serde_json::to_string_pretty(&new_nonbreaking).unwrap(),
        )
        .unwrap();
        let rc_ok = run_diff_args(DiffArgs {
            refine: vec![],
            against: Some("HEAD".to_string()),
            crate_name: None,
            dir: dir.clone(),
            features: vec![],
            offline: false,
            files: vec![idl_path.to_str().unwrap().to_string()],
        })
        .unwrap();
        assert_eq!(rc_ok, 0);

        // Breaking removal: exit 1
        let new_breaking = ContractCatalog::new("shop", "0.3.0");
        fs::write(
            &idl_path,
            serde_json::to_string_pretty(&new_breaking).unwrap(),
        )
        .unwrap();
        let rc_break = run_diff_args(DiffArgs {
            refine: vec![],
            against: Some("HEAD".to_string()),
            crate_name: None,
            dir: dir.clone(),
            features: vec![],
            offline: false,
            files: vec![idl_path.to_str().unwrap().to_string()],
        })
        .unwrap();
        assert_eq!(rc_break, 1);

        let err_too_many = run_diff_args(DiffArgs {
            refine: vec![],
            against: Some("HEAD".to_string()),
            crate_name: None,
            dir: dir.clone(),
            features: vec![],
            offline: false,
            files: vec!["a.json".to_string(), "b.json".to_string()],
        })
        .unwrap_err();
        assert!(
            err_too_many.contains("pass zero files or one tracked IDL file path"),
            "got: {err_too_many}"
        );

        let err_flag_ref = run_diff_args(DiffArgs {
            refine: vec![],
            against: Some("--upload-pack=evil".to_string()),
            crate_name: None,
            dir: dir.clone(),
            features: vec![],
            offline: false,
            files: vec![idl_path.to_str().unwrap().to_string()],
        })
        .unwrap_err();
        assert!(err_flag_ref.contains("must not start with `-`"), "got: {err_flag_ref}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_catches_status_constraints_subschemas_and_added_format_bounds() {
        let base_field = FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: "tags".into(),
            type_name: "Vec<String>".into(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let score_field = FieldSchema {
            name: "score".into(),
            type_name: "f64".into(),
            ..base_field.clone()
        };
        let old = ContractCatalog::new("app", "0.1.0")
            .with_operations(vec![
                OperationSpec::new("submit", None, "OkView").with_route("POST", "/submit", Some(200)),
            ])
            .with_models(vec![ModelSchema::struct_model(
                "Payload",
                vec![base_field.clone(), score_field.clone()],
            )]);

        let mut new_tags = base_field;
        new_tags.items = Some(Box::new(FieldSchema {
            name: "item".into(),
            type_name: "item".into(),
            invariants: vec![InvariantSpec {
                code: "INVALID_SLUG".into(),
                field: None,
                kind: "slug".into(),
                detail: String::new(),
                scope: None,
            }],
            ..score_field.clone()
        }));
        let mut new_score = score_field;
        new_score.invariants = vec![InvariantSpec {
            code: "NUMBER_TOO_LARGE".into(),
            field: Some("score".into()),
            kind: "number_max".into(),
            detail: "100".into(),
            scope: None,
        }];
        let mut new_model = ModelSchema::struct_model("Payload", vec![new_tags, new_score]);
        new_model.invariants = vec![InvariantSpec {
            code: "BAD_PAYLOAD".into(),
            field: None,
            kind: "constraint".into(),
            detail: "self.score > 0.0".into(),
            scope: None,
        }];

        let new = ContractCatalog::new("app", "0.2.0")
            .with_operations(vec![
                OperationSpec::new("submit", None, "OkView").with_route("POST", "/submit", Some(201)),
            ])
            .with_models(vec![new_model]);

        let rep = diff_catalogs(&old, &new);
        assert!(rep.breaking.iter().any(|m| m.contains("status changed")), "{:?}", rep.breaking);
        assert!(rep.breaking.iter().any(|m| m.contains("tags[]") && m.contains("slug")), "{:?}", rep.breaking);
        assert!(rep.breaking.iter().any(|m| m.contains("score") && m.contains("added max bound")), "{:?}", rep.breaking);
        assert!(rep.breaking.iter().any(|m| m.contains("BAD_PAYLOAD")), "{:?}", rep.breaking);
    }
}
