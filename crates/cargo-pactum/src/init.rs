use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use heck::{ToKebabCase, ToSnakeCase};

use crate::skill::install_skill;

const PACTUM_VERSION_REQ: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);

#[derive(Args, Debug, Clone)]
pub(crate) struct InitArgs {
    /// Project name (defaults to directory name)
    pub name: Option<String>,
    /// Target directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Also scaffold a pure FFI-free `*-logic` crate for shared business logic
    #[arg(long = "with-logic")]
    pub with_logic: bool,
    /// Extra target setup (e.g. wasm,node,python,swift,kotlin,go,cs)
    #[arg(long, value_delimiter = ',')]
    pub targets: Vec<String>,
    /// Skip scaffolding `.agents/skills/pactum/`
    #[arg(long = "no-skill")]
    pub no_skill: bool,
    /// Also create `.claude/skills -> ../.agents/skills` symlink
    #[arg(long)]
    pub claude: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RepoLayout {
    Empty,
    Workspace,
    SinglePackage,
}

pub(crate) fn run_init_args(args: InitArgs) -> Result<i32, String> {
    let targets: Vec<String> = args
        .targets
        .into_iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    validate_targets(&targets)?;

    let dir = args.dir;
    let raw_name = args.name.unwrap_or_else(|| {
        let name_source = if dir.exists() {
            fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone())
        } else if dir.file_name().is_some() {
            dir.clone()
        } else {
            std::env::current_dir().unwrap_or_else(|_| dir.clone())
        };
        name_source
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("app")
            .to_string()
    });
    let slug = raw_name.to_kebab_case();
    if slug.is_empty() {
        return Err("project name must contain alphanumeric characters".to_string());
    }
    if slug.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        return Err(format!(
            "project name `{slug}` must start with an ASCII letter (Cargo/Rust crate names cannot start with a digit)"
        ));
    }

    let opts = InitOptions {
        dir,
        slug,
        with_logic: args.with_logic,
        targets,
        install_agent_skill: !args.no_skill,
        claude: args.claude,
    };

    let summary = init_project(&opts)?;
    for line in summary {
        println!("{line}");
    }
    Ok(0)
}

pub(crate) struct InitOptions {
    pub dir: PathBuf,
    pub slug: String,
    pub with_logic: bool,
    pub targets: Vec<String>,
    pub install_agent_skill: bool,
    pub claude: bool,
}

fn canonical_target_lang(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "python" | "py" => Some("python"),
        "swift" | "ios" => Some("swift"),
        "kotlin" | "kt" | "android" => Some("kotlin"),
        "go" | "golang" => Some("go"),
        "cs" | "csharp" | "dotnet" => Some("cs"),
        "node" | "napi" => Some("node"),
        "wasm" | "wasm2" => Some("wasm"),
        _ => None,
    }
}

pub(crate) fn validate_targets(targets: &[String]) -> Result<(), String> {
    for raw in targets {
        if canonical_target_lang(raw).is_none() {
            return Err(format!(
                "unknown --targets value `{raw}` (expected one of: python, swift, kotlin, go, cs, node, wasm)"
            ));
        }
    }
    Ok(())
}

pub(crate) fn init_project(opts: &InitOptions) -> Result<Vec<String>, String> {
    validate_targets(&opts.targets)?;
    let dir = &opts.dir;
    fs::create_dir_all(dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;

    let root_cargo = dir.join("Cargo.toml");
    let layout = if !root_cargo.exists() {
        RepoLayout::Empty
    } else {
        let content = fs::read_to_string(&root_cargo)
            .map_err(|e| format!("failed to read {}: {e}", root_cargo.display()))?;
        let doc = content
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| format!("failed to parse {}: {e}", root_cargo.display()))?;
        if doc.contains_key("workspace") {
            RepoLayout::Workspace
        } else {
            RepoLayout::SinglePackage
        }
    };

    let has_wasm = opts
        .targets
        .iter()
        .any(|t| canonical_target_lang(t) == Some("wasm"));
    let has_node = opts
        .targets
        .iter()
        .any(|t| canonical_target_lang(t) == Some("node"));

    let (contract_rel, logic_rel, node_rel) = match layout {
        RepoLayout::Empty => (
            "contract".to_string(),
            "logic".to_string(),
            "bindings-node".to_string(),
        ),
        RepoLayout::Workspace => {
            if dir.join("crates").is_dir() {
                (
                    format!("crates/{}-contract", opts.slug),
                    format!("crates/{}-logic", opts.slug),
                    format!("crates/{}-node", opts.slug),
                )
            } else {
                (
                    format!("{}-contract", opts.slug),
                    format!("{}-logic", opts.slug),
                    format!("{}-node", opts.slug),
                )
            }
        }
        RepoLayout::SinglePackage => (
            format!("crates/{}-contract", opts.slug),
            format!("crates/{}-logic", opts.slug),
            format!("crates/{}-node", opts.slug),
        ),
    };

    let contract_pkg = format!("{}-contract", opts.slug);
    let logic_pkg = format!("{}-logic", opts.slug);
    let node_pkg = format!("{}-node", opts.slug);

    if dir.join(&contract_rel).join("Cargo.toml").exists() {
        return Err(format!(
            "contract crate already exists at {}",
            dir.join(&contract_rel).display()
        ));
    }
    if opts.with_logic && dir.join(&logic_rel).join("Cargo.toml").exists() {
        return Err(format!(
            "logic crate already exists at {}",
            dir.join(&logic_rel).display()
        ));
    }
    if has_node && dir.join(&node_rel).join("Cargo.toml").exists() {
        return Err(format!(
            "Node NAPI crate already exists at {}",
            dir.join(&node_rel).display()
        ));
    }

    let mut summary = Vec::new();
    let mut new_members = Vec::new();

    if opts.with_logic {
        write_logic_crate(&dir.join(&logic_rel), &logic_pkg)?;
        new_members.push(logic_rel.clone());
        summary.push(format!("created logic crate: {logic_rel} ({logic_pkg})"));
    }

    write_contract_crate(
        &dir.join(&contract_rel),
        &contract_pkg,
        &opts.slug,
        opts.with_logic.then_some((logic_pkg.as_str(), &logic_rel, &contract_rel)),
    )?;
    new_members.push(contract_rel.clone());
    summary.push(format!("created contract crate: {contract_rel} ({contract_pkg})"));

    if has_node {
        write_node_crate(&dir.join(&node_rel), &node_pkg, &contract_pkg, &contract_rel, &node_rel)?;
        new_members.push(node_rel.clone());
        summary.push(format!("created Node NAPI crate: {node_rel} ({node_pkg})"));
    }

    if has_wasm {
        let ubrn_path = dir.join("ubrn.config.yaml");
        if !ubrn_path.exists() {
            let ubrn_yaml = format!(
                "rust:\n  directory: .\n  manifestPath: {contract_rel}/Cargo.toml\nwasm2:\n  features:\n    - uniffi\n  ts: src/generated\n"
            );
            fs::write(&ubrn_path, ubrn_yaml)
                .map_err(|e| format!("failed to write {}: {e}", ubrn_path.display()))?;
            summary.push("created ubrn.config.yaml for WASM2".to_string());
        }
    }

    match layout {
        RepoLayout::Empty => {
            let members_toml = new_members
                .iter()
                .map(|m| format!("    \"{m}\","))
                .collect::<Vec<_>>()
                .join("\n");
            let cargo_toml = format!(
                "[workspace]\n\
                 resolver = \"2\"\n\
                 members = [\n\
                 {members_toml}\n\
                 ]\n\
                 \n\
                 [profile.release]\n\
                 opt-level = \"z\"\n\
                 lto = true\n\
                 codegen-units = 1\n\
                 strip = \"debuginfo\"\n\
                 \n\
                 [profile.wasm]\n\
                 inherits = \"release\"\n\
                 panic = \"abort\"\n\
                 strip = true\n"
            );
            fs::write(&root_cargo, cargo_toml)
                .map_err(|e| format!("failed to write {}: {e}", root_cargo.display()))?;
            summary.push("created Cargo.toml workspace".to_string());
        }
        RepoLayout::Workspace => {
            let existing = fs::read_to_string(&root_cargo)
                .map_err(|e| format!("failed to read {}: {e}", root_cargo.display()))?;
            let updated = insert_workspace_members(&existing, &new_members, has_wasm)?;
            fs::write(&root_cargo, updated)
                .map_err(|e| format!("failed to update {}: {e}", root_cargo.display()))?;
            summary.push("updated root Cargo.toml workspace members".to_string());
        }
        RepoLayout::SinglePackage => {
            let existing = fs::read_to_string(&root_cargo)
                .map_err(|e| format!("failed to read {}: {e}", root_cargo.display()))?;
            let updated = insert_workspace_members(&existing, &new_members, has_wasm)?;
            fs::write(&root_cargo, updated)
                .map_err(|e| format!("failed to update {}: {e}", root_cargo.display()))?;
            summary.push("added [workspace] to existing Cargo.toml".to_string());
            summary.push(format!(
                "tip: to use this contract from your root Rust crate, add `{contract_pkg} = {{ path = \"{contract_rel}\" }}` to [dependencies]"
            ));
        }
    }

    let pactum_toml_path = dir.join("pactum.toml");
    if !pactum_toml_path.exists() {
        if let Some(toml) = render_pactum_toml(&contract_pkg, &node_pkg, &node_rel, &opts.targets) {
            fs::write(&pactum_toml_path, toml)
                .map_err(|e| format!("failed to write {}: {e}", pactum_toml_path.display()))?;
            summary.push("created pactum.toml (run `cargo pactum bindgen --all`)".to_string());
        }
    }

    if opts.install_agent_skill {
        let skill_dir = install_skill(dir, false, opts.claude)?;
        summary.push(format!("installed agent skill: {}", skill_dir.display()));
    }

    summary.push("next: run `cargo test --workspace` and `cargo pactum check`".to_string());
    Ok(summary)
}

/// Render a `pactum.toml` with one `[[target]]` per recognised `--targets` entry.
fn render_pactum_toml(
    contract_pkg: &str,
    node_pkg: &str,
    node_rel: &str,
    targets: &[String],
) -> Option<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for raw in targets {
        let Some(lang) = canonical_target_lang(raw) else {
            continue;
        };
        if seen.contains(&lang) {
            continue;
        }
        seen.push(lang);
        let block = match lang {
            "node" => format!(
                "[[target]]\nlang = \"node\"\ncrate = \"{node_pkg}\"\nout = \"{node_rel}\"\n"
            ),
            "wasm" => "[[target]]\nlang = \"wasm\"\ndir = \".\"\nrelease = true\n".to_string(),
            other => format!(
                "[[target]]\nlang = \"{other}\"\ncrate = \"{contract_pkg}\"\nout = \"bindings/{other}\"\n"
            ),
        };
        blocks.push(block);
    }
    if blocks.is_empty() {
        return None;
    }
    Some(format!(
        "# Binding targets for `cargo pactum bindgen --all` and boundary checks for `cargo pactum check`.\n\n{}",
        blocks.join("\n")
    ))
}

fn insert_workspace_members(
    cargo_toml: &str,
    new_members: &[String],
    add_wasm_profile: bool,
) -> Result<String, String> {
    let mut doc = cargo_toml
        .parse::<toml_edit::DocumentMut>()
        .map_err(|e| format!("failed to parse Cargo.toml: {e}"))?;

    let ws_item = doc
        .as_table_mut()
        .entry("workspace")
        .or_insert_with(|| toml_edit::Item::Table(toml_edit::Table::new()));
    let ws_table = ws_item
        .as_table_like_mut()
        .ok_or("Cargo.toml `[workspace]` is not a table")?;
    if !ws_table.contains_key("resolver") {
        ws_table.insert("resolver", toml_edit::value("2"));
    }

    let members_item = ws_table.entry("members").or_insert_with(|| {
        let mut arr = toml_edit::Array::new();
        arr.set_trailing("\n");
        arr.set_trailing_comma(true);
        toml_edit::value(arr)
    });
    let members = members_item
        .as_array_mut()
        .ok_or("Cargo.toml `[workspace].members` is not an array")?;

    let is_multiline = members.is_empty()
        || members.iter().any(|v| {
            v.decor()
                .prefix()
                .and_then(|p| p.as_str())
                .is_some_and(|s| s.contains('\n'))
        });
    if is_multiline {
        members.set_trailing_comma(true);
        members.set_trailing("\n");
    }

    let existing: Vec<String> = members
        .iter()
        .filter_map(|v| v.as_str().map(ToString::to_string))
        .collect();
    for m in new_members {
        let covered = existing.iter().any(|c| {
            c == m
                || ((c.contains('*') || c.contains('?') || c.contains('['))
                    && glob::Pattern::new(c).is_ok_and(|pat| pat.matches(m)))
        });
        if !covered {
            if is_multiline {
                let mut val = toml_edit::Value::from(m.as_str());
                val.decor_mut().set_prefix("\n    ");
                members.push_formatted(val);
            } else {
                members.push(m.as_str());
            }
        }
    }

    if add_wasm_profile {
        let profile_item = doc.as_table_mut().entry("profile").or_insert_with(|| {
            let mut t = toml_edit::Table::new();
            t.set_implicit(true);
            toml_edit::Item::Table(t)
        });
        if let Some(profile_table) = profile_item.as_table_like_mut() {
            if !profile_table.contains_key("wasm") {
                let mut wasm = toml_edit::Table::new();
                wasm.insert("inherits", toml_edit::value("release"));
                wasm.insert("panic", toml_edit::value("abort"));
                wasm.insert("strip", toml_edit::value(true));
                profile_table.insert("wasm", toml_edit::Item::Table(wasm));
            }
        }
    }

    Ok(doc.to_string())
}

fn write_logic_crate(dir: &Path, pkg_name: &str) -> Result<(), String> {
    fs::create_dir_all(dir.join("src"))
        .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
    let cargo_toml = format!(
        "[package]\n\
         name = \"{pkg_name}\"\n\
         version = \"0.1.0\"\n\
         edition = \"2021\"\n\
         rust-version = \"1.90\"\n\
         \n\
         [dependencies]\n\
         pactum = \"{PACTUM_VERSION_REQ}\"\n"
    );
    fs::write(dir.join("Cargo.toml"), cargo_toml)
        .map_err(|e| format!("failed to write {pkg_name} Cargo.toml: {e}"))?;

    let lib_rs = "//! Pure business logic shared across surfaces (calculations, state transitions, permissions, derived state, parsers, and validation).\n\
         //! Keep free of IO, async runtimes, and FFI.\n\
         \n\
         use pactum::{define_rule, Error};\n\
         \n\
         define_rule! {\n\
             pub rule non_blank_label: String => [\n\
                 norm(trim),\n\
                 check(string(min = 1, max = 120)),\n\
             ];\n\
         }\n\
         \n\
         /// Normalize a label using the shared rule.\n\
         pub fn clean_label(input: &str) -> Result<String, Error> {\n\
             non_blank_label::parse(input.to_string()).map_err(Error::from_issues)\n\
         }\n";
    fs::write(dir.join("src/lib.rs"), lib_rs)
        .map_err(|e| format!("failed to write {pkg_name} src/lib.rs: {e}"))?;
    Ok(())
}

fn write_contract_crate(
    dir: &Path,
    pkg_name: &str,
    slug: &str,
    logic_dep: Option<(&str, &str, &str)>,
) -> Result<(), String> {
    fs::create_dir_all(dir.join("src"))
        .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
    fs::create_dir_all(dir.join("tests"))
        .map_err(|e| format!("failed to create {}/tests: {e}", dir.display()))?;

    let logic_dep_line = match logic_dep {
        Some((lpkg, lrel, crel)) => {
            let rel_path = relative_path(crel, lrel);
            format!("{lpkg} = {{ path = \"{rel_path}\" }}\n")
        }
        None => String::new(),
    };

    let cargo_toml = format!(
        "[package]\n\
         name = \"{pkg_name}\"\n\
         version = \"0.1.0\"\n\
         edition = \"2021\"\n\
         rust-version = \"1.90\"\n\
         \n\
         [lib]\n\
         crate-type = [\"cdylib\", \"staticlib\", \"rlib\"]\n\
         \n\
         [features]\n\
         default = []\n\
         uniffi = [\"dep:uniffi\"]\n\
         \n\
         [dependencies]\n\
         {logic_dep_line}\
         async-trait = \"0.1\"\n\
         pactum = \"{PACTUM_VERSION_REQ}\"\n\
         serde = {{ version = \"1.0\", features = [\"derive\"] }}\n\
         uniffi = {{ version = \"=0.31.2\", optional = true }}\n\
         \n\
         [target.'cfg(target_arch = \"wasm32\")'.dependencies]\n\
         uniffi = {{ version = \"=0.31.2\", features = [\"wasm-unstable-single-threaded\"] }}\n\
         uniffi-runtime-wasm = \"=0.31.0-8\"\n"
    );
    fs::write(dir.join("Cargo.toml"), cargo_toml)
        .map_err(|e| format!("failed to write {pkg_name} Cargo.toml: {e}"))?;

    let lib_rs = format!(
        "//! Transport-free contract crate for `{slug}`. Keep free of IO, databases, and routers.\n\
         \n\
         use serde::{{Deserialize, Serialize}};\n\
         use pactum::{{contract, define_rule, export, Model}};\n\
         \n\
         pub mod logic;\n\
         pub use logic::*;\n\
         \n\
         #[cfg(feature = \"uniffi\")]\n\
         pactum::setup_uniffi!();\n\
         \n\
         define_rule! {{\n\
             pub rule display_label: String => [\n\
                 norm(trim),\n\
                 check(string(min = 1, max = 120)),\n\
             ];\n\
         }}\n\
         \n\
         #[export]\n\
         #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]\n\
         #[serde(rename_all = \"camelCase\")]\n\
         pub struct HealthView {{\n\
             pub ok: bool,\n\
         }}\n\
         \n\
         contract! {{\n\
             name: \"{slug}\",\n\
             operations: [\n\
                 health() -> HealthView @ GET \"/health\" = 200,\n\
             ],\n\
             models: [HealthView],\n\
         }}\n"
    );
    fs::write(dir.join("src/lib.rs"), lib_rs)
        .map_err(|e| format!("failed to write {pkg_name} src/lib.rs: {e}"))?;

    let logic_rs = match logic_dep {
        Some((lpkg, _, _)) => {
            let lident = lpkg.to_snake_case();
            format!(
                "//! Shared pure business logic for `{slug}` (calculations, state transitions, permissions, derived state, and validation).\n\
                 \n\
                 use pactum::{{export, Error}};\n\
                 \n\
                 /// Pure domain logic forwarded from `{lpkg}`.\n\
                 #[export]\n\
                 pub fn normalize_label(input: &str) -> Result<String, Error> {{\n\
                     {lident}::clean_label(input)\n\
                 }}\n"
            )
        }
        None => "//! Shared pure business logic across surfaces (calculations, state transitions, permissions, derived state, and validation).\n\
             \n\
             use pactum::{export, Error};\n\
             \n\
             /// Pure domain logic shared identically across clients and servers.\n\
             #[export]\n\
             pub fn normalize_label(input: &str) -> Result<String, Error> {\n\
                 crate::display_label::parse(input.to_string()).map_err(Error::from_issues)\n\
             }\n"
            .to_string(),
    };
    fs::write(dir.join("src/logic.rs"), logic_rs)
        .map_err(|e| format!("failed to write {pkg_name} src/logic.rs: {e}"))?;

    let pkg_ident = pkg_name.to_snake_case();
    let roundtrip_rs = format!(
        "use pactum::Format;\n\
         use {pkg_ident}::{{contract_openapi_json, decode_health_view, encode_health_view, normalize_label, Endpoint, HealthView}};\n\
         \n\
         #[test]\n\
         fn contract_round_trip_and_logic() {{\n\
             for fmt in [Format::Json, Format::Binary] {{\n\
                 let bytes = encode_health_view(HealthView {{ ok: true }}, fmt).unwrap();\n\
                 let decoded = decode_health_view(&bytes, fmt).unwrap();\n\
                 assert!(decoded.ok);\n\
             }}\n\
             assert_eq!(Endpoint::Health.path(), \"/health\");\n\
             assert_eq!(normalize_label(\"  Ready  \").unwrap(), \"Ready\");\n\
             assert!(normalize_label(\"   \").is_err());\n\
             assert!(contract_openapi_json().unwrap().contains(\"/health\"));\n\
         }}\n"
    );
    fs::write(dir.join("tests/roundtrip.rs"), roundtrip_rs)
        .map_err(|e| format!("failed to write {pkg_name} tests/roundtrip.rs: {e}"))?;

    Ok(())
}

fn write_node_crate(
    dir: &Path,
    node_pkg: &str,
    contract_pkg: &str,
    contract_rel: &str,
    node_rel: &str,
) -> Result<(), String> {
    fs::create_dir_all(dir.join("src"))
        .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
    let rel_contract = relative_path(node_rel, contract_rel);
    let cargo_toml = format!(
        "[package]\n\
         name = \"{node_pkg}\"\n\
         version = \"0.1.0\"\n\
         edition = \"2021\"\n\
         rust-version = \"1.90\"\n\
         \n\
         [lib]\n\
         crate-type = [\"cdylib\"]\n\
         \n\
         [dependencies]\n\
         {contract_pkg} = {{ path = \"{rel_contract}\" }}\n\
         napi = {{ version = \"=3.16.3\", default-features = false, features = [\"napi6\", \"async\"] }}\n\
         napi-derive = \"=3.7.2\"\n\
         pactum = \"{PACTUM_VERSION_REQ}\"\n\
         serde_json = \"1.0\"\n\
         \n\
         [build-dependencies]\n\
         napi-build = \"=2.7.0\"\n"
    );
    fs::write(dir.join("Cargo.toml"), cargo_toml)
        .map_err(|e| format!("failed to write {node_pkg} Cargo.toml: {e}"))?;
    fs::write(dir.join("build.rs"), "fn main() {\n    napi_build::setup();\n}\n")
        .map_err(|e| format!("failed to write {node_pkg} build.rs: {e}"))?;

    let contract_ident = contract_pkg.to_snake_case();
    let lib_rs = format!(
        "use {contract_ident} as contract;\n\
         use napi::bindgen_prelude::*;\n\
         use napi_derive::napi;\n\
         \n\
         pactum::setup_napi!();\n\
         \n\
         #[napi]\n\
         pub fn contract_operations(env: &Env) -> Result<Unknown<'_>> {{\n\
             let value = serde_json::to_value(contract::contract_operations())\n\
                 .map_err(|e| Error::from_reason(e.to_string()))?;\n\
             json_to_napi(env, &value)\n\
         }}\n\
         \n\
         #[napi]\n\
         pub fn contract_openapi_json() -> Result<String> {{\n\
             contract::contract_openapi_json().map_err(pactum_err_to_napi)\n\
         }}\n"
    );
    fs::write(dir.join("src/lib.rs"), lib_rs)
        .map_err(|e| format!("failed to write {node_pkg} src/lib.rs: {e}"))?;

    Ok(())
}

fn relative_path(from_rel: &str, to_rel: &str) -> String {
    let from_parts: Vec<&str> = from_rel.split('/').filter(|s| !s.is_empty()).collect();
    let to_parts: Vec<&str> = to_rel.split('/').filter(|s| !s.is_empty()).collect();
    let mut common = 0usize;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut parts = vec![".."; from_parts.len() - common];
    parts.extend_from_slice(&to_parts[common..]);
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn init_greenfield_and_workspace_and_single_package() {
        let base = env::temp_dir().join(format!("pactum-init-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        // 1. Greenfield
        let green = base.join("green");
        init_project(&InitOptions {
            dir: green.clone(),
            slug: "billing".into(),
            with_logic: true,
            targets: vec!["wasm".into(), "node".into()],
            install_agent_skill: true,
            claude: true,
        })
        .unwrap();
        assert!(green.join("Cargo.toml").exists());
        assert!(green.join("contract/Cargo.toml").exists());
        assert!(green.join("logic/Cargo.toml").exists());
        assert!(green.join("bindings-node/Cargo.toml").exists());
        assert!(green.join("ubrn.config.yaml").exists());
        let cfg = crate::config::load_pactum_config(&green.join("pactum.toml")).unwrap();
        let langs: Vec<&str> = cfg.targets.iter().map(|t| t.lang.as_str()).collect();
        assert_eq!(langs, vec!["wasm", "node"]);
        assert_eq!(cfg.targets[1].crate_name.as_deref(), Some("billing-node"));
        assert!(green.join("pactum.toml").exists());
        assert!(green.join(".agents/skills/pactum/SKILL.md").exists());
        assert!(green.join(".agents/skills/pactum/references/setup-and-adoption.md").exists());
        assert!(fs::symlink_metadata(green.join(".claude/skills")).is_ok());

        // 2. Existing workspace
        let ws = base.join("ws");
        fs::create_dir_all(ws.join("crates/api")).unwrap();
        fs::write(
            ws.join("Cargo.toml"),
            "[workspace]\nresolver = \"2\"\nmembers = [\n    \"crates/api\",\n]\n",
        )
        .unwrap();
        init_project(&InitOptions {
            dir: ws.clone(),
            slug: "orders".into(),
            with_logic: false,
            targets: vec![],
            install_agent_skill: false,
            claude: false,
        })
        .unwrap();
        let ws_toml = fs::read_to_string(ws.join("Cargo.toml")).unwrap();
        assert!(ws_toml.contains("\"crates/api\""));
        assert!(ws_toml.contains("\"crates/orders-contract\""));
        assert!(ws.join("crates/orders-contract/src/lib.rs").exists());

        // 3. Existing single-package crate
        let single = base.join("single");
        fs::create_dir_all(single.join("src")).unwrap();
        fs::write(
            single.join("Cargo.toml"),
            "[package]\nname = \"my-app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        init_project(&InitOptions {
            dir: single.clone(),
            slug: "my-app".into(),
            with_logic: false,
            targets: vec![],
            install_agent_skill: false,
            claude: false,
        })
        .unwrap();
        let single_toml = fs::read_to_string(single.join("Cargo.toml")).unwrap();
        assert!(single_toml.contains("[workspace]"));
        assert!(single_toml.contains("\"crates/my-app-contract\""));

        let all_dir = base.join("all-targets");
        init_project(&InitOptions {
            dir: all_dir.clone(),
            slug: "multi".into(),
            with_logic: false,
            targets: vec![
                "python".into(),
                "swift".into(),
                "kotlin".into(),
                "go".into(),
                "cs".into(),
                "node".into(),
                "wasm2".into(),
            ],
            install_agent_skill: false,
            claude: false,
        })
        .unwrap();
        let all_cfg = crate::config::load_pactum_config(&all_dir.join("pactum.toml")).unwrap();
        let langs: Vec<&str> = all_cfg.targets.iter().map(|t| t.lang.as_str()).collect();
        assert_eq!(langs, vec!["python", "swift", "kotlin", "go", "cs", "node", "wasm"]);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn render_pactum_toml_covers_all_languages_and_aliases_and_parses() {
        let targets: Vec<String> = [
            "py", "ios", "kt", "android", "golang", "dotnet", "NAPI", "wasm2", "python", "bogus",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let toml = render_pactum_toml("shop-contract", "shop-node", "crates/shop-node", &targets).unwrap();
        let cfg = crate::config::parse_pactum_config(&toml).unwrap();
        let langs: Vec<&str> = cfg.targets.iter().map(|t| t.lang.as_str()).collect();
        assert_eq!(langs, vec!["python", "swift", "kotlin", "go", "cs", "node", "wasm"]);
        assert_eq!(cfg.targets[0].crate_name.as_deref(), Some("shop-contract"));
        assert!(cfg.targets[6].release);
        assert!(render_pactum_toml("a", "b", "c", &[]).is_none());
        assert!(render_pactum_toml("a", "b", "c", &["bogus".to_string()]).is_none());
    }

    #[test]
    fn init_rejects_unknown_target_typos_without_creating_dir() {
        let dir = env::temp_dir().join(format!("pactum-init-bad-target-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let err = run_init_args(InitArgs {
            dir: dir.clone(),
            name: Some("shop".into()),
            with_logic: false,
            targets: vec!["pyhton".into()],
            no_skill: true,
            claude: false,
        })
        .unwrap_err();
        assert!(err.contains("unknown --targets value `pyhton`"), "got: {err}");
        assert!(!dir.exists(), "should not create directory on invalid target");

        let bad_slug_err = run_init_args(InitArgs {
            dir: dir.clone(),
            name: Some("!!!".into()),
            with_logic: false,
            targets: vec![],
            no_skill: true,
            claude: false,
        })
        .unwrap_err();
        assert!(bad_slug_err.contains("alphanumeric"), "got: {bad_slug_err}");
        assert!(!dir.exists(), "should not create directory on invalid slug");

        let digit_slug_err = run_init_args(InitArgs {
            dir: dir.clone(),
            name: Some("123app".into()),
            with_logic: false,
            targets: vec![],
            no_skill: true,
            claude: false,
        })
        .unwrap_err();
        assert!(
            digit_slug_err.contains("Cargo/Rust crate names cannot start with a digit"),
            "got: {digit_slug_err}"
        );
        assert!(!dir.exists(), "should not create directory on digit-leading slug");
    }
}
