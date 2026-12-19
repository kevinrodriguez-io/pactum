use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Args;
use serde::Serialize;

use crate::bindgen::which_in_path;
use crate::check::{discover_pactum_crates, validate_skill_dir};
use crate::config::{load_pactum_config, PactumConfig};

const MIN_RUSTC: (u32, u32, u32) = (1, 90, 0);
const EXPECTED_UNIFFI: &str = "0.31.2";
const EXPECTED_UBJS: &str = "0.31.0-8";

#[derive(Args, Debug, Clone)]
pub(crate) struct DoctorArgs {
    /// Workspace or crate directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Optional explicit path to `pactum.toml`
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Print machine-readable JSON report
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DoctorCheck {
    pub name: String,
    pub status: &'static str, // "pass" | "warn" | "fail"
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remediation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DoctorReport {
    pub ok: bool,
    pub checks: Vec<DoctorCheck>,
}

impl DoctorCheck {
    fn pass(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status: "pass",
            detail: detail.into(),
            remediation: None,
        }
    }

    fn warn(
        name: impl Into<String>,
        detail: impl Into<String>,
        remediation: Option<String>,
    ) -> Self {
        Self {
            name: name.into(),
            status: "warn",
            detail: detail.into(),
            remediation,
        }
    }

    fn fail(
        name: impl Into<String>,
        detail: impl Into<String>,
        remediation: Option<String>,
    ) -> Self {
        Self {
            name: name.into(),
            status: "fail",
            detail: detail.into(),
            remediation,
        }
    }
}

pub(crate) fn parse_rustc_version(stdout: &str) -> Option<(u32, u32, u32)> {
    let token = stdout.split_whitespace().nth(1)?;
    let core = token.split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

pub(crate) fn parse_node_major(stdout: &str) -> Option<u32> {
    let trimmed = stdout.trim().trim_start_matches('v');
    trimmed.split('.').next()?.parse().ok()
}

pub(crate) fn parse_cargo_lock_versions(lock_text: &str, pkg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_pkg = false;
    let mut matched_name = false;
    let target_line = format!("name = \"{pkg}\"");

    for line in lock_text.lines().map(str::trim) {
        if line == "[[package]]" {
            in_pkg = true;
            matched_name = false;
            continue;
        }
        if !in_pkg {
            continue;
        }
        if line == target_line {
            matched_name = true;
        } else if matched_name {
            if let Some(rest) = line.strip_prefix("version = \"") {
                if let Some(ver) = rest.strip_suffix('"') {
                    if !out.iter().any(|v| v == ver) {
                        out.push(ver.to_string());
                    }
                    matched_name = false;
                }
            }
        }
    }
    out
}

pub(crate) fn build_doctor_report(dir: &Path, cfg_override: Option<&Path>) -> DoctorReport {
    let mut checks = Vec::new();

    // 1. rustc MSRV check
    match Command::new("rustc").arg("--version").output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            match parse_rustc_version(&text) {
                Some(ver) if ver >= MIN_RUSTC => {
                    checks.push(DoctorCheck::pass("rustc", format!("{text} (>= 1.90.0)")));
                }
                Some(ver) => {
                    checks.push(DoctorCheck::fail(
                        "rustc",
                        format!(
                            "found {}.{}.{}, requires >= {}.{}.{}",
                            ver.0, ver.1, ver.2, MIN_RUSTC.0, MIN_RUSTC.1, MIN_RUSTC.2
                        ),
                        Some("rustup update stable".to_string()),
                    ));
                }
                None => {
                    checks.push(DoctorCheck::warn(
                        "rustc",
                        format!("could not parse rustc version from `{text}`"),
                        None,
                    ));
                }
            }
        }
        _ => checks.push(DoctorCheck::fail(
            "rustc",
            "rustc not found on PATH",
            Some("Install Rust 1.90+ from https://rustup.rs".to_string()),
        )),
    }

    // 2. pactum.toml check
    let cfg_path = cfg_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dir.join("pactum.toml"));
    let base_dir = cfg_override
        .and_then(|p| p.parent().filter(|parent| !parent.as_os_str().is_empty()))
        .unwrap_or(dir);
    let parsed_cfg: Option<PactumConfig> = if cfg_path.exists() {
        match load_pactum_config(&cfg_path) {
            Ok(cfg) => {
                checks.push(DoctorCheck::pass(
                    "pactum.toml",
                    format!(
                        "{} ({} target(s), {} artifact(s))",
                        cfg_path.display(),
                        cfg.targets.len(),
                        cfg.artifacts.len()
                    ),
                ));
                Some(cfg)
            }
            Err(err) => {
                checks.push(DoctorCheck::fail("pactum.toml", err, None));
                None
            }
        }
    } else if cfg_override.is_some() {
        checks.push(DoctorCheck::fail(
            "pactum.toml",
            format!("config file not found: {}", cfg_path.display()),
            None,
        ));
        None
    } else {
        checks.push(DoctorCheck::pass(
            "pactum.toml",
            "no pactum.toml found (optional)",
        ));
        None
    };

    // 3. Contract / logic crate discovery
    let configured_crates = parsed_cfg
        .as_ref()
        .filter(|c| !c.check.crates.is_empty())
        .map(|c| c.check.crates.clone());
    match configured_crates {
        Some(crates) => {
            checks.push(DoctorCheck::pass(
                "crates",
                format!("configured in [check].crates: {}", crates.join(", ")),
            ));
        }
        None => match discover_pactum_crates(dir) {
            Ok(crates) if !crates.is_empty() => {
                checks.push(DoctorCheck::pass(
                    "crates",
                    format!("discovered {} crate(s): {}", crates.len(), crates.join(", ")),
                ));
            }
            Ok(_) => {
                checks.push(DoctorCheck::warn(
                    "crates",
                    "no `*-contract` or `*-logic` crates found",
                    Some("Run `cargo pactum init <name>` or set `[check].crates` in pactum.toml".to_string()),
                ));
            }
            Err(err) => {
                checks.push(DoctorCheck::warn("crates", err, None));
            }
        },
    }

    // 4. Cargo.lock uniffi version alignment
    let lock_path = dir.join("Cargo.lock");
    if let Ok(lock_text) = fs::read_to_string(&lock_path) {
        let uniffi_versions = parse_cargo_lock_versions(&lock_text, "uniffi");
        if uniffi_versions.is_empty() {
            checks.push(DoctorCheck::pass(
                "uniffi",
                "not in Cargo.lock (pure-Rust / OpenAPI-only workspace)",
            ));
        } else if uniffi_versions.len() == 1 && uniffi_versions[0] == EXPECTED_UNIFFI {
            checks.push(DoctorCheck::pass(
                "uniffi",
                format!("Cargo.lock matches embedded bindgen version {EXPECTED_UNIFFI}"),
            ));
        } else {
            checks.push(DoctorCheck::warn(
                "uniffi",
                format!(
                    "Cargo.lock has uniffi [{}], expected {EXPECTED_UNIFFI} for built-in bindgen",
                    uniffi_versions.join(", ")
                ),
                Some(format!(
                    "Pin `uniffi = \"={EXPECTED_UNIFFI}\"` in Cargo.toml to match cargo-pactum"
                )),
            ));
        }
    }

    // 5. Configured target toolchain checks
    if let Some(cfg) = &parsed_cfg {
        let langs: BTreeSet<&str> = cfg.targets.iter().map(|t| t.lang.as_str()).collect();

        if langs.contains("wasm") || langs.contains("wasm2") {
            let has_wasm_target = Command::new("rustup")
                .args(["target", "list", "--installed"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .is_some_and(|o| {
                    String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .any(|l| l.trim() == "wasm32-unknown-unknown")
                });
            if has_wasm_target {
                checks.push(DoctorCheck::pass(
                    "target:wasm32",
                    "wasm32-unknown-unknown target installed",
                ));
            } else {
                checks.push(DoctorCheck::fail(
                    "target:wasm32",
                    "wasm32-unknown-unknown target not installed",
                    Some("rustup target add wasm32-unknown-unknown".to_string()),
                ));
            }

            if which_in_path("wasm-opt") {
                checks.push(DoctorCheck::pass("tool:wasm-opt", "wasm-opt found on PATH"));
            } else {
                checks.push(DoctorCheck::warn(
                    "tool:wasm-opt",
                    "wasm-opt not found on PATH (optional, shrinks release WASM)",
                    Some("Install binaryen (`brew install binaryen` or system package)".to_string()),
                ));
            }

            if which_in_path("npx") {
                checks.push(DoctorCheck::pass("tool:npx", "npx found on PATH"));
            } else {
                checks.push(DoctorCheck::fail(
                    "tool:npx",
                    "npx not found on PATH (required for `wasm` target)",
                    Some("Install Node.js 18+ from https://nodejs.org".to_string()),
                ));
            }

            for t in cfg
                .targets
                .iter()
                .filter(|t| t.lang == "wasm" || t.lang == "wasm2")
            {
                let target_dir = t
                    .dir
                    .as_deref()
                    .map(|p| if p.is_absolute() { p.to_path_buf() } else { base_dir.join(p) })
                    .unwrap_or_else(|| base_dir.to_path_buf());
                let ubrn_cfg = t
                    .config
                    .as_deref()
                    .map(|p| if p.is_absolute() { p.to_path_buf() } else { target_dir.join(p) })
                    .unwrap_or_else(|| target_dir.join("ubrn.config.yaml"));
                if !ubrn_cfg.exists() {
                    checks.push(DoctorCheck::warn(
                        format!("wasm:{}", target_dir.display()),
                        format!("missing {}", ubrn_cfg.display()),
                        None,
                    ));
                }
                let pkg_json = target_dir.join("package.json");
                if let Ok(raw_pkg) = fs::read_to_string(&pkg_json) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_pkg) {
                        for dep_name in ["@ubjs/core", "@ubjs/wasm", "uniffi-bindgen-react-native"] {
                            let ver = val
                                .get("dependencies")
                                .and_then(|d| d.get(dep_name))
                                .or_else(|| val.get("devDependencies").and_then(|d| d.get(dep_name)))
                                .and_then(|v| v.as_str());
                            if let Some(v) = ver {
                                if !v.contains(EXPECTED_UBJS) {
                                    checks.push(DoctorCheck::warn(
                                        format!("wasm:{dep_name}"),
                                        format!(
                                            "{} has `{dep_name}` = `{v}` (expected `{EXPECTED_UBJS}`)",
                                            pkg_json.display()
                                        ),
                                        Some(format!("Pin `{dep_name}` to `{EXPECTED_UBJS}`")),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        if langs.contains("go") {
            let local_wrapper = dir.join("uniffi-bindgen/Cargo.toml").exists();
            if which_in_path("uniffi-bindgen-go") || local_wrapper {
                checks.push(DoctorCheck::pass(
                    "tool:uniffi-bindgen-go",
                    if which_in_path("uniffi-bindgen-go") {
                        "uniffi-bindgen-go found on PATH"
                    } else {
                        "workspace uniffi-bindgen/Cargo.toml available"
                    },
                ));
            } else {
                checks.push(DoctorCheck::fail(
                    "tool:uniffi-bindgen-go",
                    "uniffi-bindgen-go not found on PATH",
                    Some("cargo install --git https://github.com/NordSecurity/uniffi-bindgen-go --tag v0.7.1+v0.31.0".to_string()),
                ));
            }
        }

        if langs.contains("cs") || langs.contains("csharp") {
            let local_wrapper = dir.join("uniffi-bindgen/Cargo.toml").exists();
            if which_in_path("uniffi-bindgen-cs") || local_wrapper {
                checks.push(DoctorCheck::pass(
                    "tool:uniffi-bindgen-cs",
                    if which_in_path("uniffi-bindgen-cs") {
                        "uniffi-bindgen-cs found on PATH"
                    } else {
                        "workspace uniffi-bindgen/Cargo.toml available"
                    },
                ));
            } else {
                checks.push(DoctorCheck::fail(
                    "tool:uniffi-bindgen-cs",
                    "uniffi-bindgen-cs not found on PATH",
                    Some("cargo install --git https://github.com/NordSecurity/uniffi-bindgen-cs --tag v0.11.1+v0.31.0".to_string()),
                ));
            }
        }

        if langs.contains("node") || langs.contains("napi") {
            match Command::new("node").arg("--version").output() {
                Ok(out) if out.status.success() => {
                    let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    match parse_node_major(&raw) {
                        Some(major) if major >= 18 => {
                            checks.push(DoctorCheck::pass("tool:node", format!("Node.js {raw} (>= 18)")));
                        }
                        Some(major) => {
                            checks.push(DoctorCheck::fail(
                                "tool:node",
                                format!("Node.js v{major} found, requires >= 18"),
                                Some("Upgrade Node.js to 18+".to_string()),
                            ));
                        }
                        None => {
                            checks.push(DoctorCheck::warn(
                                "tool:node",
                                format!("could not parse node version `{raw}`"),
                                None,
                            ));
                        }
                    }
                }
                _ => checks.push(DoctorCheck::fail(
                    "tool:node",
                    "node not found on PATH (required for `node` target)",
                    Some("Install Node.js 18+ from https://nodejs.org".to_string()),
                )),
            }
        }
    }

    // 6. Agent skill validation
    let skill_dir = dir.join(".agents/skills/pactum");
    if skill_dir.exists() {
        match validate_skill_dir(&skill_dir) {
            Ok(()) => checks.push(DoctorCheck::pass(
                "skill",
                format!("valid Agent Skills spec at {}", skill_dir.display()),
            )),
            Err(err) => checks.push(DoctorCheck::fail("skill", err, None)),
        }
    }

    let ok = !checks.iter().any(|c| c.status == "fail");
    DoctorReport { ok, checks }
}

pub(crate) fn run_doctor_args(args: DoctorArgs) -> Result<i32, String> {
    let report = build_doctor_report(&args.dir, args.config.as_deref());
    if args.json {
        let json = serde_json::to_string_pretty(&report)
            .map_err(|e| format!("failed to serialize doctor report: {e}"))?;
        println!("{json}");
    } else {
        for check in &report.checks {
            let tag = match check.status {
                "pass" => "PASS",
                "warn" => "WARN",
                _ => "FAIL",
            };
            println!("[{tag}] {}: {}", check.name, check.detail);
            if let Some(fix) = &check.remediation {
                println!("       fix: {fix}");
            }
        }
    }
    Ok(if report.ok { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rustc_and_node_versions() {
        assert_eq!(
            parse_rustc_version("rustc 1.90.0 (1159e78c4 2025-09-14)"),
            Some((1, 90, 0))
        );
        assert_eq!(
            parse_rustc_version("rustc 1.97.1-nightly (abc 2026-01-01)"),
            Some((1, 97, 1))
        );
        assert_eq!(parse_rustc_version("bogus"), None);
        assert_eq!(parse_node_major("v22.14.0\n"), Some(22));
        assert_eq!(parse_node_major("18.0.0"), Some(18));
    }

    #[test]
    fn parses_cargo_lock_uniffi_versions() {
        let lock = r#"
[[package]]
name = "serde"
version = "1.0.229"

[[package]]
name = "uniffi"
version = "0.31.2"
"#;
        assert_eq!(
            parse_cargo_lock_versions(lock, "uniffi"),
            vec!["0.31.2".to_string()]
        );
        assert!(parse_cargo_lock_versions(lock, "nonexistent").is_empty());
    }

    #[test]
    fn doctor_passes_on_workspace_root_and_serializes_json() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let report = build_doctor_report(repo_root, None);
        assert!(
            report.checks.iter().any(|c| c.name == "rustc" && c.status == "pass"),
            "expected rustc pass: {report:?}"
        );
        assert!(
            report.checks.iter().any(|c| c.name == "pactum.toml" && c.status == "pass"),
            "expected pactum.toml pass: {report:?}"
        );
        let serialized = serde_json::to_string(&report).unwrap();
        let val: serde_json::Value = serde_json::from_str(&serialized).unwrap();
        assert!(val["checks"].is_array());
    }
}
