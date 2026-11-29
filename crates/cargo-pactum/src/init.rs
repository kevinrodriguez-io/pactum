use std::fs;
use std::path::{Path, PathBuf};

use heck::{ToKebabCase, ToSnakeCase, ToUpperCamelCase};

use crate::check::extract_workspace_members;
use crate::skill::install_skill;

#[derive(Debug, Clone, PartialEq, Eq)]
enum RepoLayout {
    Empty,
    Workspace,
    SinglePackage,
}

pub fn run_init(args: &[String]) -> Result<i32, String> {
    let mut name: Option<String> = None;
    let mut dir = PathBuf::from(".");
    let mut with_logic = false;
    let mut targets: Vec<String> = Vec::new();
    let mut install_agent_skill = true;
    let mut claude = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                i += 1;
                let val = args.get(i).ok_or("--dir requires a directory path")?;
                dir = PathBuf::from(val);
            }
            "--with-logic" => with_logic = true,
            "--targets" => {
                i += 1;
                let val = args.get(i).ok_or("--targets requires a comma-separated list")?;
                for t in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    targets.push(t.to_ascii_lowercase());
                }
            }
            "--no-skill" => install_agent_skill = false,
            "--claude" => claude = true,
            "-h" | "--help" => {
                print_init_help();
                return Ok(0);
            }
            arg if !arg.starts_with('-') && name.is_none() => {
                name = Some(arg.to_string());
            }
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }

    let resolved_dir = if dir.exists() {
        fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone())
    } else {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone())
    };

    let raw_name = name.unwrap_or_else(|| {
        resolved_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("app")
            .to_string()
    });
    let slug = raw_name.to_kebab_case();
    if slug.is_empty() {
        return Err("project name must contain alphanumeric characters".to_string());
    }

    let opts = InitOptions {
        dir: dir.clone(),
        slug: slug.clone(),
        with_logic,
        targets,
        install_agent_skill,
        claude,
    };

    let summary = init_project(&opts)?;
    for line in summary {
        println!("{line}");
    }
    Ok(0)
}

fn print_init_help() {
    println!(
        "Usage: cargo pactum init [name] [options]\n\
         \n\
         Options:\n\
         \t--dir <path>       Target directory (default: .)\n\
         \t--with-logic       Also scaffold a pure FFI-free `*-logic` crate for shared business logic\n\\
         \t--targets <csv>    Extra target setup (e.g. wasm,node,python,swift,kotlin,go,cs)\n\
         \t--no-skill         Skip scaffolding `.agents/skills/pactum/`\n\
         \t--claude           Also create `.claude/skills -> ../.agents/skills` symlink"
    );
}

pub(crate) struct InitOptions {
    pub dir: PathBuf,
    pub slug: String,
    pub with_logic: bool,
    pub targets: Vec<String>,
    pub install_agent_skill: bool,
    pub claude: bool,
}

pub(crate) fn init_project(opts: &InitOptions) -> Result<Vec<String>, String> {
    let dir = &opts.dir;
    fs::create_dir_all(dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;

    let root_cargo = dir.join("Cargo.toml");
    let layout = if !root_cargo.exists() {
        RepoLayout::Empty
    } else {
        let content = fs::read_to_string(&root_cargo)
            .map_err(|e| format!("failed to read {}: {e}", root_cargo.display()))?;
        if content.contains("[workspace]") {
            RepoLayout::Workspace
        } else {
            RepoLayout::SinglePackage
        }
    };

    let has_wasm = opts.targets.iter().any(|t| t == "wasm" || t == "wasm2");
    let has_node = opts.targets.iter().any(|t| t == "node" || t == "napi");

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
            let updated = insert_workspace_members(&existing, &new_members, has_wasm);
            fs::write(&root_cargo, updated)
                .map_err(|e| format!("failed to update {}: {e}", root_cargo.display()))?;
            summary.push("updated root Cargo.toml workspace members".to_string());
        }
        RepoLayout::SinglePackage => {
            let mut existing = fs::read_to_string(&root_cargo)
                .map_err(|e| format!("failed to read {}: {e}", root_cargo.display()))?;
            if !existing.ends_with('\n') {
                existing.push('\n');
            }
            let members_toml = new_members
                .iter()
                .map(|m| format!("    \"{m}\","))
                .collect::<Vec<_>>()
                .join("\n");
            existing.push_str(&format!("\n[workspace]\nmembers = [\n{members_toml}\n]\n"));
            if has_wasm && !existing.contains("[profile.wasm]") {
                existing.push_str(
                    "\n[profile.wasm]\ninherits = \"release\"\npanic = \"abort\"\nstrip = true\n",
                );
            }
            fs::write(&root_cargo, existing)
                .map_err(|e| format!("failed to update {}: {e}", root_cargo.display()))?;
            summary.push("added [workspace] to existing Cargo.toml".to_string());
            summary.push(format!(
                "tip: to use this contract from your root Rust crate, add `{contract_pkg} = {{ path = \"{contract_rel}\" }}` to [dependencies]"
            ));
        }
    }

    if opts.install_agent_skill {
        let skill_dir = install_skill(dir, false, opts.claude)?;
        summary.push(format!("installed agent skill: {}", skill_dir.display()));
    }

    summary.push("next: run `cargo test --workspace` and `cargo pactum check`".to_string());
    Ok(summary)
}

fn insert_workspace_members(cargo_toml: &str, new_members: &[String], add_wasm_profile: bool) -> String {
    let current = extract_workspace_members(cargo_toml);
    let to_add: Vec<&String> = new_members
        .iter()
        .filter(|m| !current.iter().any(|c| c == *m))
        .collect();

    let mut result = String::new();
    if !to_add.is_empty() {
        let mut in_workspace = false;
        let mut in_members = false;
        let mut inserted = false;
        for line in cargo_toml.lines() {
            let trimmed = line.trim();
            if !inserted && trimmed.starts_with('[') && !in_members {
                in_workspace = trimmed == "[workspace]";
            }
            if !inserted && in_workspace && !in_members {
                if let Some(rest) = trimmed.strip_prefix("members") {
                    if let Some(after_eq) = rest.trim().strip_prefix('=') {
                        if after_eq.contains(']') {
                            let eq_idx = line.find('=').unwrap();
                            let open_idx = line[eq_idx..].find('[').map(|p| eq_idx + p).unwrap();
                            let close_abs = line[eq_idx..].find(']').map(|p| eq_idx + p).unwrap();
                            let before_items = line[open_idx + 1..close_abs].trim();
                            let mut items = Vec::new();
                            if !before_items.is_empty() {
                                items.push(before_items.trim_end_matches(',').to_string());
                            }
                            for m in &to_add {
                                items.push(format!("\"{m}\""));
                            }
                            result.push_str(&line[..open_idx + 1]);
                            result.push_str(&items.join(", "));
                            result.push_str(&line[close_abs..]);
                            result.push('\n');
                            inserted = true;
                            continue;
                        } else {
                            in_members = true;
                        }
                    }
                }
            } else if !inserted && in_members && trimmed.starts_with(']') {
                for m in &to_add {
                    result.push_str(&format!("    \"{m}\",\n"));
                }
                in_members = false;
                inserted = true;
            }
            result.push_str(line);
            result.push('\n');
        }
        if !inserted {
            if !result.ends_with('\n') {
                result.push('\n');
            }
            result.push_str("members = [\n");
            for m in &to_add {
                result.push_str(&format!("    \"{m}\",\n"));
            }
            result.push_str("]\n");
        }
    } else {
        result.push_str(cargo_toml);
    }

    if add_wasm_profile && !result.contains("[profile.wasm]") {
        if !result.ends_with('\n') {
            result.push('\n');
        }
        result.push_str(
            "\n[profile.wasm]\ninherits = \"release\"\npanic = \"abort\"\nstrip = true\n",
        );
    }
    result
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
         pactum = \"0.3\"\n"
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
         pactum = \"0.3\"\n\
         serde = {{ version = \"1.0\", features = [\"derive\"] }}\n\
         thiserror = \"2.0\"\n\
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
         pactum = \"0.3\"\n\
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

    let camel_pkg = node_pkg.to_upper_camel_case();
    let _ = camel_pkg;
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

        let _ = fs::remove_dir_all(&base);
    }
}
