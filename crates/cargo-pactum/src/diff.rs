use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pactum_annotations::{FieldSchema, InvariantSpec, ModelKind, ModelSchema};
use pactum_core::{
    render_agent_tools_json, render_json_schema, render_openapi_json, render_typescript,
    ContractCatalog, RouteBinding,
};

fn write_or_print(output: &str, out_path: Option<&str>) -> Result<(), String> {
    if let Some(dest) = out_path {
        let p = Path::new(dest);
        if let Some(parent) = p.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let content = if output.ends_with('\n') {
            output.to_string()
        } else {
            format!("{output}\n")
        };
        fs::write(p, content).map_err(|e| format!("failed to write {dest}: {e}"))?;
        println!("wrote {dest}");
    } else {
        print!("{output}");
        if !output.ends_with('\n') {
            println!();
        }
    }
    Ok(())
}

pub fn run_schema(args: &[String]) -> Result<i32, String> {
    let mut idl_path: Option<String> = None;
    let mut format = "json-schema".to_string();
    let mut out_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                i += 1;
                format = args
                    .get(i)
                    .ok_or("--format requires json-schema, agent-tools, or typescript")?
                    .clone();
            }
            "--out" | "-o" => {
                i += 1;
                out_path = Some(
                    args.get(i)
                        .ok_or("--out requires a file path")?
                        .clone(),
                );
            }
            "-h" | "--help" => {
                println!(
                    "Usage: cargo pactum schema <idl.json> [--format json-schema|agent-tools|typescript] [--out <file>]"
                );
                return Ok(0);
            }
            arg if !arg.starts_with('-') && idl_path.is_none() => {
                idl_path = Some(arg.to_string());
            }
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }
    let path = idl_path.ok_or(
        "usage: cargo pactum schema <idl.json> [--format json-schema|agent-tools|typescript] [--out <file>]",
    )?;
    let raw = fs::read_to_string(&path).map_err(|e| format!("failed to read {path}: {e}"))?;
    let catalog: ContractCatalog =
        serde_json::from_str(&raw).map_err(|e| format!("invalid IDL JSON: {e}"))?;
    let output = match format.as_str() {
        "json-schema" => render_json_schema(&catalog).map_err(|e| e.to_string())?,
        "agent-tools" => render_agent_tools_json(&catalog).map_err(|e| e.to_string())?,
        "typescript" | "ts" => render_typescript(&catalog).map_err(|e| e.to_string())?,
        other => return Err(format!("unknown format `{other}`")),
    };
    write_or_print(&output, out_path.as_deref())?;
    Ok(0)
}

pub fn run_typescript(args: &[String]) -> Result<i32, String> {
    let mut idl_path: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" | "-o" => {
                i += 1;
                out_path = Some(
                    args.get(i)
                        .ok_or("--out requires a file path")?
                        .clone(),
                );
            }
            "-h" | "--help" => {
                println!("Usage: cargo pactum typescript <idl.json> [--out <file>]");
                return Ok(0);
            }
            arg if !arg.starts_with('-') && idl_path.is_none() => {
                idl_path = Some(arg.to_string());
            }
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }
    let path = idl_path.ok_or("usage: cargo pactum typescript <idl.json> [--out <file>]")?;
    let raw = fs::read_to_string(&path).map_err(|e| format!("failed to read {path}: {e}"))?;
    let catalog: ContractCatalog =
        serde_json::from_str(&raw).map_err(|e| format!("invalid IDL JSON: {e}"))?;
    let output = render_typescript(&catalog).map_err(|e| e.to_string())?;
    write_or_print(&output, out_path.as_deref())?;
    Ok(0)
}

pub fn run_openapi(args: &[String]) -> Result<i32, String> {
    let mut idl_path: Option<String> = None;
    let mut routes_path: Option<String> = None;
    let mut out_path: Option<String> = None;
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
            "--out" | "-o" => {
                i += 1;
                out_path = Some(
                    args.get(i)
                        .ok_or("--out requires a file path")?
                        .clone(),
                );
            }
            "-h" | "--help" => {
                println!("Usage: cargo pactum openapi <idl.json> [--routes <routes.json>] [--out <file>]");
                return Ok(0);
            }
            arg if !arg.starts_with('-') && idl_path.is_none() => {
                idl_path = Some(arg.to_string());
            }
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }
    let path = idl_path
        .ok_or("usage: cargo pactum openapi <idl.json> [--routes routes.json] [--out <file>]")?;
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
    write_or_print(&out, out_path.as_deref())?;
    Ok(0)
}

const DIFF_USAGE: &str =
    "usage: cargo pactum diff [--refine <type>]... <old.idl.json> <new.idl.json>";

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

pub fn run_diff(args: &[String]) -> Result<i32, String> {
    let mut positional: Vec<String> = Vec::new();
    let mut opts = DiffOptions::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "-h" || arg == "--help" {
            println!("Usage: cargo pactum diff [--refine <type>]... <old.idl.json> <new.idl.json>");
            return Ok(0);
        } else if arg == "--refine" {
            i += 1;
            let val = args.get(i).ok_or_else(|| DIFF_USAGE.to_string())?;
            push_refine_types(&mut opts, val, "--refine")?;
        } else if let Some(val) = arg.strip_prefix("--refine=") {
            push_refine_types(&mut opts, val, "--refine")?;
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag `{arg}` ({DIFF_USAGE})"));
        } else {
            positional.push(arg.clone());
        }
        i += 1;
    }
    if positional.len() != 2 {
        return Err(DIFF_USAGE.to_string());
    }
    let old_raw = fs::read_to_string(&positional[0])
        .map_err(|e| format!("failed to read {}: {e}", positional[0]))?;
    let new_raw = fs::read_to_string(&positional[1])
        .map_err(|e| format!("failed to read {}: {e}", positional[1]))?;
    let old: ContractCatalog = serde_json::from_str(&old_raw).map_err(|e| e.to_string())?;
    let new: ContractCatalog = serde_json::from_str(&new_raw).map_err(|e| e.to_string())?;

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
            }
        }
    }
    for name in new_cmds.keys() {
        if !old_cmds.contains_key(name) {
            non_breaking.push(format!("command `{name}` added"));
        }
    }

    let old_ops: BTreeMap<_, _> = old.operations.iter().map(|o| (o.name.as_str(), o)).collect();
    let new_ops: BTreeMap<_, _> = new.operations.iter().map(|o| (o.name.as_str(), o)).collect();
    for (name, old_op) in &old_ops {
        match new_ops.get(name) {
            None => breaking.push(format!("operation `{name}` removed")),
            Some(new_op) => {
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
            }
        }
    }
    for name in new_ops.keys() {
        if !old_ops.contains_key(name) {
            non_breaking.push(format!("operation `{name}` added"));
        }
    }

    let old_models: BTreeMap<_, _> = old.models.iter().map(|m| (m.name.as_str(), m)).collect();
    let new_models: BTreeMap<_, _> = new.models.iter().map(|m| (m.name.as_str(), m)).collect();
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
            }
        }
    }
    for vname in new_v.keys() {
        if !old_v.contains_key(vname) {
            non_breaking.push(format!("model `{model_name}` variant `{vname}` added"));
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

fn is_refined_type(old_ty: &str, new_ty: &str, opts: &DiffOptions) -> bool {
    let old_ty = old_ty.trim();
    let new_ty = new_ty.trim();
    if new_ty.is_empty() {
        return false;
    }
    if opts.is_refined(old_ty) {
        return true;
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
                let new_max =
                    parse_bound(&ni.detail, "max").or_else(|| ni.detail.parse::<f64>().ok());
                let old_max = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind)
                    .and_then(|oi| {
                        parse_bound(&oi.detail, "max").or_else(|| oi.detail.parse::<f64>().ok())
                    });
                if let (Some(om), Some(nm)) = (old_max, new_max) {
                    if nm < om {
                        breaking.push(format!("{scope} tightened {} `{om}` -> `{nm}`", ni.code));
                    }
                } else if old_max.is_none() && new_max.is_some() {
                    breaking.push(format!("{scope} added max bound {}", ni.code));
                }
            }
            "string_min" | "list_min" => {
                let new_min =
                    parse_bound(&ni.detail, "min").or_else(|| ni.detail.parse::<f64>().ok());
                let old_min = old_inv
                    .iter()
                    .find(|oi| oi.kind == ni.kind)
                    .and_then(|oi| {
                        parse_bound(&oi.detail, "min").or_else(|| oi.detail.parse::<f64>().ok())
                    });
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
    use pactum_annotations::{CommandSpec, ModelSchema};
    use pactum_core::OperationSpec;

    #[test]
    fn diff_detects_breaking_and_non_breaking() {
        let field_a = FieldSchema {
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

        let rc1 = run_typescript(&[
            idl_path.to_str().unwrap().to_string(),
            "--out".to_string(),
            ts_out_1.to_str().unwrap().to_string(),
        ])
        .unwrap();
        assert_eq!(rc1, 0);

        let rc2 = run_schema(&[
            idl_path.to_str().unwrap().to_string(),
            "--format".to_string(),
            "typescript".to_string(),
            "--out".to_string(),
            ts_out_2.to_str().unwrap().to_string(),
        ])
        .unwrap();
        assert_eq!(rc2, 0);

        let body_1 = fs::read_to_string(&ts_out_1).unwrap();
        let body_2 = fs::read_to_string(&ts_out_2).unwrap();
        assert_eq!(body_1, body_2);
        assert!(body_1.contains("export type OkView = {\n  ok: boolean;\n};"));
        assert!(body_1.contains("export type ContractOperations = {"));
        assert!(body_1.contains("export type ContractEndpointName = \"health\";"));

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
                fields: vec![],
                invariants: vec![],
                variants: vec![VariantSchema {
                    name: "Ping".into(),
                    fields: vec![FieldSchema {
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
                    name: "account.rename".into(),
                    reply: "LiveJsonReply".into(),
                    fields: vec![field("name", "String")],
                    invariants: vec![],
                },
                CommandSpec {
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
                    name: "account.rename".into(),
                    reply: "AccountReply".into(),
                    fields: vec![field("name", "String")],
                    invariants: vec![],
                },
                CommandSpec {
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
            run_diff(&[
                old_path.to_str().unwrap().to_string(),
                new_path.to_str().unwrap().to_string(),
            ])
            .unwrap(),
            1
        );

        let rc = run_diff(&[
            "--refine".to_string(),
            "LiveJsonReply".to_string(),
            "--refine=LiveJsonBody".to_string(),
            old_path.to_str().unwrap().to_string(),
            new_path.to_str().unwrap().to_string(),
        ])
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
        assert_eq!(run_diff(&["-h".to_string()]).unwrap(), 0);
        assert_eq!(run_diff(&["--help".to_string()]).unwrap(), 0);

        let err_empty = run_diff(&[
            "--refine".to_string(),
            "".to_string(),
            "a.json".to_string(),
            "b.json".to_string(),
        ])
        .unwrap_err();
        assert!(err_empty.contains("non-empty"));

        let err_comma = run_diff(&[
            "--refine=,".to_string(),
            "a.json".to_string(),
            "b.json".to_string(),
        ])
        .unwrap_err();
        assert!(err_comma.contains("non-empty"));

        let err_flag_val = run_diff(&[
            "--refine".to_string(),
            "--bogus".to_string(),
            "a.json".to_string(),
            "b.json".to_string(),
        ])
        .unwrap_err();
        assert!(err_flag_val.contains("got flag `--bogus`"));

        let err_unknown = run_diff(&[
            "--bogus".to_string(),
            "a.json".to_string(),
            "b.json".to_string(),
        ])
        .unwrap_err();
        assert!(err_unknown.contains("unknown flag `--bogus`"));

        let field = |name: &str, ty: &str| FieldSchema {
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

        let rc = run_diff(&[
            "--refine".to_string(),
            "LiveJsonReply,LiveJsonBody".to_string(),
            old_path.to_str().unwrap().to_string(),
            new_path.to_str().unwrap().to_string(),
        ])
        .unwrap();
        assert_eq!(rc, 0);

        let _ = fs::remove_dir_all(&dir);
    }
}
