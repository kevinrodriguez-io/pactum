use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use wire_annotations::{FieldSchema, InvariantSpec, ModelKind, ModelSchema};
use wire_core::{
    render_agent_tools_json, render_json_schema, render_openapi_json, ContractCatalog,
    RouteBinding,
};

const BANNED_IO_CRATES: &[&str] = &[
    "tokio",
    "axum",
    "hyper",
    "reqwest",
    "rusqlite",
    "sqlx",
    "mio",
    "tonic",
    "actix-web",
    "warp",
];

const BANNED_CODE_TOKENS: &[&str] = &["Controller", "dispatch", "ws_channel"];

const ALLOWED_FRONTMATTER_KEYS: &[&str] = &[
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
];

fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "wire") {
        args.remove(0);
    }

    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return ExitCode::FAILURE;
    };

    let res = match cmd {
        "check" => run_check(&args[1..]),
        "diff" => run_diff(&args[1..]),
        "schema" => run_schema(&args[1..]),
        "openapi" => run_openapi(&args[1..]),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(0)
        }
        other => Err(format!("unknown subcommand `{other}`")),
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
        "cargo-wire: contract hygiene, schema rendering, and breaking-change checks\n\
         \n\
         Usage:\n\
         \tcargo wire check [--skill <dir>] [-p <crate>]\n\
         \tcargo wire diff <old.idl.json> <new.idl.json>\n\
         \tcargo wire schema <idl.json> [--format json-schema|agent-tools]\n\
         \tcargo wire openapi <idl.json> [--routes <routes.json>]"
    );
}

fn run_check(args: &[String]) -> Result<i32, String> {
    let mut skill_dir = PathBuf::from(".agents/skills/wire");
    let mut crates: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--skill" => {
                i += 1;
                let val = args.get(i).ok_or("--skill requires a directory path")?;
                skill_dir = PathBuf::from(val);
            }
            "-p" | "--package" => {
                i += 1;
                let val = args.get(i).ok_or("-p requires a crate name")?;
                crates.push(val.clone());
            }
            other => return Err(format!("unknown flag `{other}`")),
        }
        i += 1;
    }

    if crates.is_empty() {
        crates = discover_wire_crates(Path::new("."))?;
    }
    if crates.is_empty() {
        return Err("no *-contract or *-logic crates found in workspace".to_string());
    }

    for (pkg, dir) in crates.iter().map(|c| (c.clone(), find_crate_dir(Path::new("."), c))) {
        let out = Command::new("cargo")
            .args(["tree", "-p", &pkg, "-e", "normal"])
            .output()
            .map_err(|e| format!("failed to run cargo tree for {pkg}: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "cargo tree -p {pkg} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let tree = String::from_utf8_lossy(&out.stdout);
        for banned in BANNED_IO_CRATES {
            if tree.lines().any(|line| line.contains(&format!(" {banned} v")) || line.starts_with(&format!("{banned} v"))) {
                return Err(format!("wire crate `{pkg}` pulls banned IO crate `{banned}`"));
            }
        }
        if let Some(crate_dir) = dir {
            scan_dir_for_banned_tokens(&crate_dir.join("src"), &pkg)?;
        }
        if pkg.ends_with("-logic") {
            println!("ok logic crate: {pkg}");
        } else {
            println!("ok contract crate: {pkg}");
        }
    }

    if skill_dir.exists() {
        validate_skill_dir(&skill_dir)?;
        println!("ok skill spec: {}", skill_dir.display());
    }

    Ok(0)
}

fn discover_wire_crates(root: &Path) -> Result<Vec<String>, String> {
    let cargo_toml = fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| format!("failed to read root Cargo.toml: {e}"))?;
    let mut out = Vec::new();
    for line in cargo_toml.lines() {
        let trimmed = line.trim().trim_matches(',');
        if let Some(member) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            let member_toml = root.join(member).join("Cargo.toml");
            if let Ok(content) = fs::read_to_string(member_toml) {
                if let Some(name) = extract_package_name(&content) {
                    if name.ends_with("-contract") || name.ends_with("-logic") {
                        out.push(name);
                    }
                }
            }
        }
    }
    Ok(out)
}

fn find_crate_dir(root: &Path, pkg: &str) -> Option<PathBuf> {
    let cargo_toml = fs::read_to_string(root.join("Cargo.toml")).ok()?;
    for line in cargo_toml.lines() {
        let trimmed = line.trim().trim_matches(',');
        if let Some(member) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            let dir = root.join(member);
            if let Ok(content) = fs::read_to_string(dir.join("Cargo.toml")) {
                if extract_package_name(&content).as_deref() == Some(pkg) {
                    return Some(dir);
                }
            }
        }
    }
    None
}

fn extract_package_name(cargo_toml: &str) -> Option<String> {
    let mut in_pkg = false;
    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_pkg = trimmed == "[package]";
            continue;
        }
        if in_pkg {
            if let Some(rest) = trimmed.strip_prefix("name") {
                let rest = rest.trim();
                if let Some(val) = rest.strip_prefix('=') {
                    return Some(val.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    None
}

fn scan_dir_for_banned_tokens(dir: &Path, pkg: &str) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir_for_banned_tokens(&path, pkg)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            for (idx, line) in text.lines().enumerate() {
                let code_part = line.split("//").next().unwrap_or("");
                for token in BANNED_CODE_TOKENS {
                    if code_part.contains(token) {
                        return Err(format!(
                            "contract crate `{pkg}` contains banned handler/router token `{token}` at {}:{}",
                            path.display(),
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_skill_dir(skill_dir: &Path) -> Result<(), String> {
    let skill_md = skill_dir.join("SKILL.md");
    let content = fs::read_to_string(&skill_md)
        .map_err(|e| format!("failed to read {}: {e}", skill_md.display()))?;
    let lines: Vec<&str> = content.lines().collect();
    if lines.len() >= 500 {
        return Err(format!(
            "SKILL.md has {} lines; must stay under 500",
            lines.len()
        ));
    }
    if lines.first().copied() != Some("---") {
        return Err("SKILL.md missing starting YAML frontmatter `---`".to_string());
    }
    let Some(end_idx) = lines.iter().skip(1).position(|l| *l == "---").map(|i| i + 1) else {
        return Err("SKILL.md missing closing YAML frontmatter `---`".to_string());
    };

    let mut skill_name: Option<String> = None;
    for fm_line in &lines[1..end_idx] {
        if fm_line.trim().is_empty() || fm_line.starts_with(' ') || fm_line.starts_with('\t') {
            continue;
        }
        let Some((key, val)) = fm_line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if !ALLOWED_FRONTMATTER_KEYS.contains(&key) {
            return Err(format!(
                "SKILL.md frontmatter key `{key}` is not one of the 6 allowed Agent Skills spec keys"
            ));
        }
        if key == "name" {
            skill_name = Some(val.trim().trim_matches('"').to_string());
        }
    }

    let expected_name = skill_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("invalid skill directory name")?;
    if skill_name.as_deref() != Some(expected_name) {
        return Err(format!(
            "SKILL.md `name` ({skill_name:?}) must match directory `{expected_name}`"
        ));
    }

    // Verify all markdown file links are 1 level deep and exist.
    for (line_no, line) in lines.iter().enumerate() {
        let mut rest = *line;
        while let Some(pos) = rest.find("](") {
            let after = &rest[pos + 2..];
            let Some(end) = after.find(')') else { break };
            let target = after[..end].trim();
            rest = &after[end + 1..];
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with('#')
                || target.starts_with("file://")
            {
                continue;
            }
            let clean = target.split('#').next().unwrap_or(target);
            if clean.is_empty() {
                continue;
            }
            let slash_count = clean.matches('/').count();
            if slash_count > 1 || clean.starts_with("..") {
                return Err(format!(
                    "SKILL.md:{} link `{clean}` must be at most one level deep",
                    line_no + 1
                ));
            }
            if !skill_dir.join(clean).exists() {
                return Err(format!(
                    "SKILL.md:{} references missing file `{clean}`",
                    line_no + 1
                ));
            }
        }
    }

    Ok(())
}

fn run_schema(args: &[String]) -> Result<i32, String> {
    let mut idl_path: Option<String> = None;
    let mut format = "json-schema".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                i += 1;
                format = args
                    .get(i)
                    .ok_or("--format requires json-schema or agent-tools")?
                    .clone();
            }
            arg if !arg.starts_with('-') && idl_path.is_none() => {
                idl_path = Some(arg.to_string());
            }
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }
    let path = idl_path.ok_or("usage: cargo wire schema <idl.json> [--format json-schema|agent-tools]")?;
    let raw = fs::read_to_string(&path).map_err(|e| format!("failed to read {path}: {e}"))?;
    let catalog: ContractCatalog =
        serde_json::from_str(&raw).map_err(|e| format!("invalid IDL JSON: {e}"))?;
    let output = match format.as_str() {
        "json-schema" => render_json_schema(&catalog).map_err(|e| e.to_string())?,
        "agent-tools" => render_agent_tools_json(&catalog).map_err(|e| e.to_string())?,
        other => return Err(format!("unknown format `{other}`")),
    };
    println!("{output}");
    Ok(0)
}

fn run_openapi(args: &[String]) -> Result<i32, String> {
    let mut idl_path: Option<String> = None;
    let mut routes_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--routes" => {
                i += 1;
                routes_path = Some(
                    args.get(i)
                        .ok_or("--routes requires a JSON file path")?
                        .clone(),
                );
            }
            arg if !arg.starts_with('-') && idl_path.is_none() => {
                idl_path = Some(arg.to_string());
            }
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }
    let path = idl_path.ok_or("usage: cargo wire openapi <idl.json> [--routes routes.json]")?;
    let raw = fs::read_to_string(&path).map_err(|e| format!("failed to read {path}: {e}"))?;
    let catalog: ContractCatalog =
        serde_json::from_str(&raw).map_err(|e| format!("invalid IDL JSON: {e}"))?;
    let overrides: Option<BTreeMap<String, RouteBinding>> = match routes_path {
        Some(rp) => {
            let rraw = fs::read_to_string(&rp).map_err(|e| format!("failed to read {rp}: {e}"))?;
            Some(serde_json::from_str(&rraw).map_err(|e| format!("invalid routes JSON: {e}"))?)
        }
        None => None,
    };
    let out = render_openapi_json(&catalog, overrides.as_ref()).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiffReport {
    pub breaking: Vec<String>,
    pub non_breaking: Vec<String>,
}

fn run_diff(args: &[String]) -> Result<i32, String> {
    if args.len() != 2 {
        return Err("usage: cargo wire diff <old.idl.json> <new.idl.json>".to_string());
    }
    let old_raw = fs::read_to_string(&args[0]).map_err(|e| format!("failed to read {}: {e}", args[0]))?;
    let new_raw = fs::read_to_string(&args[1]).map_err(|e| format!("failed to read {}: {e}", args[1]))?;
    let old: ContractCatalog = serde_json::from_str(&old_raw).map_err(|e| e.to_string())?;
    let new: ContractCatalog = serde_json::from_str(&new_raw).map_err(|e| e.to_string())?;

    let report = diff_catalogs(&old, &new);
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

pub(crate) fn diff_catalogs(old: &ContractCatalog, new: &ContractCatalog) -> DiffReport {
    let mut breaking = Vec::new();
    let mut non_breaking = Vec::new();

    // Events
    let old_events: BTreeSet<&str> = old.events.iter().map(String::as_str).collect();
    let new_events: BTreeSet<&str> = new.events.iter().map(String::as_str).collect();
    for ev in old_events.difference(&new_events) {
        breaking.push(format!("event `{ev}` removed"));
    }
    for ev in new_events.difference(&old_events) {
        non_breaking.push(format!("event `{ev}` added"));
    }

    // Commands
    let old_cmds: BTreeMap<_, _> = old.commands.iter().map(|c| (c.name.as_str(), c)).collect();
    let new_cmds: BTreeMap<_, _> = new.commands.iter().map(|c| (c.name.as_str(), c)).collect();
    for (name, old_cmd) in &old_cmds {
        match new_cmds.get(name) {
            None => breaking.push(format!("command `{name}` removed")),
            Some(new_cmd) => {
                if old_cmd.reply != new_cmd.reply {
                    breaking.push(format!(
                        "command `{name}` reply changed `{}` -> `{}`",
                        old_cmd.reply, new_cmd.reply
                    ));
                }
                diff_fields(
                    &format!("command `{name}`"),
                    &old_cmd.fields,
                    &new_cmd.fields,
                    &mut breaking,
                    &mut non_breaking,
                );
            }
        }
    }
    for name in new_cmds.keys() {
        if !old_cmds.contains_key(name) {
            non_breaking.push(format!("command `{name}` added"));
        }
    }

    // Operations
    let old_ops: BTreeMap<_, _> = old.operations.iter().map(|o| (o.name.as_str(), o)).collect();
    let new_ops: BTreeMap<_, _> = new.operations.iter().map(|o| (o.name.as_str(), o)).collect();
    for (name, old_op) in &old_ops {
        match new_ops.get(name) {
            None => breaking.push(format!("operation `{name}` removed")),
            Some(new_op) => {
                if old_op.body != new_op.body {
                    breaking.push(format!(
                        "operation `{name}` body changed `{:?}` -> `{:?}`",
                        old_op.body, new_op.body
                    ));
                }
                if old_op.response != new_op.response {
                    breaking.push(format!(
                        "operation `{name}` response changed `{}` -> `{}`",
                        old_op.response, new_op.response
                    ));
                }
                if old_op.method != new_op.method || old_op.path != new_op.path {
                    breaking.push(format!(
                        "operation `{name}` route changed `{:?} {:?}` -> `{:?} {:?}`",
                        old_op.method, old_op.path, new_op.method, new_op.path
                    ));
                }
            }
        }
    }
    for name in new_ops.keys() {
        if !old_ops.contains_key(name) {
            non_breaking.push(format!("operation `{name}` added"));
        }
    }

    // Models
    let old_models: BTreeMap<_, _> = old.models.iter().map(|m| (m.name.as_str(), m)).collect();
    let new_models: BTreeMap<_, _> = new.models.iter().map(|m| (m.name.as_str(), m)).collect();
    for (name, old_m) in &old_models {
        match new_models.get(name) {
            None => breaking.push(format!("model `{name}` removed")),
            Some(new_m) => {
                if old_m.kind != new_m.kind {
                    breaking.push(format!("model `{name}` kind changed"));
                } else if old_m.kind == ModelKind::Struct {
                    diff_fields(
                        &format!("model `{name}`"),
                        &old_m.fields,
                        &new_m.fields,
                        &mut breaking,
                        &mut non_breaking,
                    );
                } else if old_m.kind == ModelKind::Enum {
                    diff_enum_variants(name, old_m, new_m, &mut breaking, &mut non_breaking);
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
    breaking: &mut Vec<String>,
    non_breaking: &mut Vec<String>,
) {
    let old_v: BTreeMap<_, _> = old_m.variants.iter().map(|v| (v.name.as_str(), v)).collect();
    let new_v: BTreeMap<_, _> = new_m.variants.iter().map(|v| (v.name.as_str(), v)).collect();
    for (vname, ov) in &old_v {
        match new_v.get(vname) {
            None => breaking.push(format!("model `{model_name}` variant `{vname}` removed")),
            Some(nv) => diff_fields(
                &format!("model `{model_name}.{vname}`"),
                &ov.fields,
                &nv.fields,
                breaking,
                non_breaking,
            ),
        }
    }
    for vname in new_v.keys() {
        if !old_v.contains_key(vname) {
            non_breaking.push(format!("model `{model_name}` variant `{vname}` added"));
        }
    }
}

fn diff_fields(
    scope: &str,
    old_fields: &[FieldSchema],
    new_fields: &[FieldSchema],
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
                    breaking.push(format!(
                        "{scope} field `{fname}` type changed `{}` -> `{}`",
                        of.type_name, nf.type_name
                    ));
                }
                if of.optional && !nf.optional {
                    breaking.push(format!("{scope} field `{fname}` became required"));
                }
                diff_invariants(
                    &format!("{scope}.{fname}"),
                    &of.invariants,
                    &nf.invariants,
                    breaking,
                );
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

fn diff_invariants(
    scope: &str,
    old_inv: &[InvariantSpec],
    new_inv: &[InvariantSpec],
    breaking: &mut Vec<String>,
) {
    for ni in new_inv {
        match ni.kind.as_str() {
            "string_max" | "list_max" => {
                let new_max = parse_bound(&ni.detail, "max").or_else(|| ni.detail.parse::<f64>().ok());
                let old_max = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind)
                    .and_then(|oi| parse_bound(&oi.detail, "max").or_else(|| oi.detail.parse::<f64>().ok()));
                if let (Some(om), Some(nm)) = (old_max, new_max) {
                    if nm < om {
                        breaking.push(format!("{scope} tightened {} `{om}` -> `{nm}`", ni.code));
                    }
                } else if old_max.is_none() && new_max.is_some() {
                    breaking.push(format!("{scope} added max bound {}", ni.code));
                }
            }
            "string_min" | "list_min" => {
                let new_min = parse_bound(&ni.detail, "min").or_else(|| ni.detail.parse::<f64>().ok());
                let old_min = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind)
                    .and_then(|oi| parse_bound(&oi.detail, "min").or_else(|| oi.detail.parse::<f64>().ok()));
                if let (Some(om), Some(nm)) = (old_min, new_min) {
                    if nm > om {
                        breaking.push(format!("{scope} tightened {} `{om}` -> `{nm}`", ni.code));
                    }
                } else if old_min.is_none() && new_min.is_some() {
                    breaking.push(format!("{scope} added min bound {}", ni.code));
                }
            }
            "number_max" => {
                let new_max = ni.detail.parse::<f64>().ok();
                let old_max = old_inv
                    .iter()
                    .find(|oi| oi.kind == "number_max")
                    .and_then(|oi| oi.detail.parse::<f64>().ok());
                if let (Some(om), Some(nm)) = (old_max, new_max) {
                    if nm < om {
                        breaking.push(format!("{scope} tightened max `{om}` -> `{nm}`"));
                    }
                }
            }
            "number_min" => {
                let new_min = ni.detail.parse::<f64>().ok();
                let old_min = old_inv
                    .iter()
                    .find(|oi| oi.kind == "number_min")
                    .and_then(|oi| oi.detail.parse::<f64>().ok());
                if let (Some(om), Some(nm)) = (old_min, new_min) {
                    if nm > om {
                        breaking.push(format!("{scope} tightened min `{om}` -> `{nm}`"));
                    }
                }
            }
            "one_of" => {
                if let Some(old_one) = old_inv.iter().find(|oi| oi.kind == "one_of") {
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
                }
            }
            _ => {}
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
    use wire_annotations::{CommandSpec, ModelSchema};
    use wire_core::OperationSpec;

    #[test]
    fn diff_detects_breaking_and_non_breaking() {
        let field_a = FieldSchema {
            name: "title".into(),
            type_name: "String".into(),
            optional: false,
            normalizers: vec![],
            invariants: vec![InvariantSpec {
                code: "STRING_TOO_LONG".into(),
                field: Some("title".into()),
                kind: "string_max".into(),
                detail: "max=200;unit=chars".into(),
            }],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let old = ContractCatalog::new("app", "0.1.0")
            .with_commands(vec![CommandSpec {
                name: "create".into(),
                reply: "OkView".into(),
                fields: vec![field_a.clone()],
                invariants: vec![],
            }])
            .with_operations(vec![
                OperationSpec::new("list_items", None, "ItemList").with_route("GET", "/items", Some(200)),
            ])
            .with_models(vec![ModelSchema::struct_model("Item", vec![field_a.clone()])]);

        let mut tighter = field_a;
        tighter.invariants[0].detail = "max=100;unit=chars".into();
        let new = ContractCatalog::new("app", "0.2.0")
            .with_commands(vec![CommandSpec {
                name: "create".into(),
                reply: "OkView".into(),
                fields: vec![tighter.clone()],
                invariants: vec![],
            }])
            .with_operations(vec![
                OperationSpec::new("list_items", None, "ItemList").with_route("GET", "/items", Some(200)),
                OperationSpec::new("get_item", None, "ItemView").with_route("GET", "/items/{id}", Some(200)),
            ])
            .with_events(vec!["itemCreated".into()])
            .with_models(vec![ModelSchema::struct_model("Item", vec![tighter])]);

        let report = diff_catalogs(&old, &new);
        assert_eq!(report.breaking.len(), 2); // tightened in command + model
        assert!(report.non_breaking.iter().any(|m| m.contains("get_item")));
        assert!(report.non_breaking.iter().any(|m| m.contains("itemCreated")));
    }

    #[test]
    fn validates_workspace_skill_spec() {
        let skill_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(".agents/skills/wire");
        validate_skill_dir(&skill_dir).unwrap();
    }

    #[test]
    fn discovers_both_contract_and_logic_crates() {
        let dir = env::temp_dir().join(format!("wire-cli-discover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a-contract")).unwrap();
        fs::create_dir_all(dir.join("b-logic")).unwrap();
        fs::create_dir_all(dir.join("c-host")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nmembers = [\n    \"a-contract\",\n    \"b-logic\",\n    \"c-host\",\n]\n",
        )
        .unwrap();
        fs::write(dir.join("a-contract/Cargo.toml"), "[package]\nname = \"a-contract\"\n").unwrap();
        fs::write(dir.join("b-logic/Cargo.toml"), "[package]\nname = \"b-logic\"\n").unwrap();
        fs::write(dir.join("c-host/Cargo.toml"), "[package]\nname = \"c-host\"\n").unwrap();

        let found = discover_wire_crates(&dir).unwrap();
        assert_eq!(found, vec!["a-contract", "b-logic"]);
        let _ = fs::remove_dir_all(&dir);
    }
}
