use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Args;
use serde::Serialize;

use crate::bindgen::{canonical_bindgen_lang, which_in_path, EXPECTED_BOLTFFI_VERSION};
use crate::check::{discover_pactum_crates, validate_skill_dir};
use crate::config::{load_pactum_config, PactumConfig, TargetConfig};

const MIN_RUSTC: (u32, u32, u32) = (1, 90, 0);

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

fn find_host_package_json(base_dir: &Path, target: &TargetConfig) -> Option<PathBuf> {
    let resolve = |p: &Path| {
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            base_dir.join(p)
        }
    };
    let start = if let Some(dir) = target.dir.as_deref() {
        resolve(dir)
    } else if let Some(out) = target.out.as_deref() {
        let resolved_out = resolve(out);
        // Skip `out/package.json` itself — BoltFFI generates a package.json inside `out`
        // with `"@boltffi/runtime": "*"`. Walk ancestors starting from `out.parent()`.
        resolved_out
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or(resolved_out)
    } else {
        base_dir.to_path_buf()
    };
    for ancestor in start.ancestors() {
        let candidate = ancestor.join("package.json");
        if candidate.is_file() {
            return Some(candidate);
        }
        if ancestor == base_dir {
            break;
        }
    }
    None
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

    // 4. Cargo.lock boltffi version alignment
    let lock_path = dir.join("Cargo.lock");
    if let Ok(lock_text) = fs::read_to_string(&lock_path) {
        let boltffi_versions = parse_cargo_lock_versions(&lock_text, "boltffi");
        if boltffi_versions.is_empty() {
            checks.push(DoctorCheck::pass(
                "boltffi",
                "not in Cargo.lock (pure-Rust / OpenAPI-only workspace)",
            ));
        } else if boltffi_versions.len() == 1 && boltffi_versions[0] == EXPECTED_BOLTFFI_VERSION {
            checks.push(DoctorCheck::pass(
                "boltffi",
                format!("Cargo.lock matches pinned BoltFFI version {EXPECTED_BOLTFFI_VERSION}"),
            ));
        } else {
            checks.push(DoctorCheck::warn(
                "boltffi",
                format!(
                    "Cargo.lock has boltffi [{}], expected {EXPECTED_BOLTFFI_VERSION}",
                    boltffi_versions.join(", ")
                ),
                Some(format!(
                    "Pin `boltffi = \"={EXPECTED_BOLTFFI_VERSION}\"` in Cargo.toml to match boltffi CLI"
                )),
            ));
        }
    }

    // 5. Configured target toolchain checks
    if let Some(cfg) = &parsed_cfg {
        let langs: BTreeSet<&str> = cfg.targets.iter().map(|t| t.lang.as_str()).collect();

        if !langs.is_empty() {
            match Command::new("boltffi").arg("--version").output() {
                Ok(out) if out.status.success() => {
                    let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if ver.contains(EXPECTED_BOLTFFI_VERSION) {
                        checks.push(DoctorCheck::pass("tool:boltffi", ver));
                    } else {
                        checks.push(DoctorCheck::warn(
                            "tool:boltffi",
                            format!("found `{ver}`, expected `boltffi {EXPECTED_BOLTFFI_VERSION}`"),
                            Some(format!(
                                "cargo install boltffi_cli --version {EXPECTED_BOLTFFI_VERSION} --force"
                            )),
                        ));
                    }
                }
                _ => checks.push(DoctorCheck::fail(
                    "tool:boltffi",
                    "boltffi CLI not found on PATH",
                    Some(format!(
                        "cargo install boltffi_cli --version {EXPECTED_BOLTFFI_VERSION}"
                    )),
                )),
            }
        }

        let has_wasm = cfg
            .targets
            .iter()
            .any(|t| canonical_bindgen_lang(&t.lang) == Some("wasm"));
        if has_wasm {
            let has_wasm_target = Command::new("rustup")
                .args(["target", "list", "--installed"])
                .current_dir(dir)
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
                _ => checks.push(DoctorCheck::warn(
                    "tool:node",
                    "node not found on PATH (recommended for WASM/TypeScript & Node.js targets)",
                    Some("Install Node.js 18+ from https://nodejs.org".to_string()),
                )),
            }

            let mut pkg_jsons = BTreeSet::new();
            for t in cfg
                .targets
                .iter()
                .filter(|t| canonical_bindgen_lang(&t.lang) == Some("wasm"))
            {
                if let Some(pkg_json) = find_host_package_json(base_dir, t) {
                    pkg_jsons.insert(pkg_json);
                }
            }
            let mut runtime_matched = 0usize;
            let mut runtime_warnings = 0usize;
            for pkg_json in pkg_jsons {
                if let Ok(raw_pkg) = fs::read_to_string(&pkg_json) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_pkg) {
                        let ver = val
                            .get("dependencies")
                            .and_then(|d| d.get("@boltffi/runtime"))
                            .or_else(|| {
                                val.get("devDependencies")
                                    .and_then(|d| d.get("@boltffi/runtime"))
                            })
                            .and_then(|v| v.as_str());
                        match ver {
                            Some(v) if v.contains(EXPECTED_BOLTFFI_VERSION) => {
                                runtime_matched += 1;
                            }
                            Some(v) => {
                                runtime_warnings += 1;
                                checks.push(DoctorCheck::warn(
                                    "wasm:@boltffi/runtime",
                                    format!(
                                        "{} has `@boltffi/runtime` = `{v}` (expected `{EXPECTED_BOLTFFI_VERSION}`)",
                                        pkg_json.display()
                                    ),
                                    Some(format!(
                                        "Pin `@boltffi/runtime` to `{EXPECTED_BOLTFFI_VERSION}`"
                                    )),
                                ));
                            }
                            None => {
                                runtime_warnings += 1;
                                checks.push(DoctorCheck::warn(
                                    "wasm:@boltffi/runtime",
                                    format!(
                                        "{} does not list `@boltffi/runtime`",
                                        pkg_json.display()
                                    ),
                                    Some(format!(
                                        "Add `\"@boltffi/runtime\": \"{EXPECTED_BOLTFFI_VERSION}\"` to dependencies"
                                    )),
                                ));
                            }
                        }
                    }
                }
            }
            if runtime_matched > 0 && runtime_warnings == 0 {
                checks.push(DoctorCheck::pass(
                    "wasm:@boltffi/runtime",
                    format!(
                        "{runtime_matched} package.json file(s) pin `@boltffi/runtime` {EXPECTED_BOLTFFI_VERSION}"
                    ),
                ));
            }
        }
    }

    // 6. Agent skill validation
    for (label, rel) in [
        ("skill", ".agents/skills/pactum"),
        ("skill:migrate", ".agents/skills/pactum-migrate-boltffi"),
    ] {
        let skill_dir = dir.join(rel);
        if skill_dir.exists() {
            match validate_skill_dir(&skill_dir) {
                Ok(()) => checks.push(DoctorCheck::pass(
                    label,
                    format!("valid Agent Skills spec at {}", skill_dir.display()),
                )),
                Err(err) => checks.push(DoctorCheck::fail(label, err, None)),
            }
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
    fn parses_cargo_lock_boltffi_versions() {
        let lock = r#"
[[package]]
name = "serde"
version = "1.0.229"

[[package]]
name = "boltffi"
version = "0.33.2"
"#;
        assert_eq!(
            parse_cargo_lock_versions(lock, "boltffi"),
            vec!["0.33.2".to_string()]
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
        assert!(
            report
                .checks
                .iter()
                .any(|c| c.name == "wasm:@boltffi/runtime" && c.status == "pass"),
            "expected wasm:@boltffi/runtime pass across workspace examples: {report:?}"
        );
        let serialized = serde_json::to_string(&report).unwrap();
        let val: serde_json::Value = serde_json::from_str(&serialized).unwrap();
        assert!(val["checks"].is_array());
    }

    #[test]
    fn doctor_checks_host_package_json_for_out_only_and_nodejs_targets() {
        let tmp = std::env::temp_dir().join(format!("pactum-doctor-wasm-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("app/src/generated")).unwrap();
        // Generated BoltFFI package.json inside `out` must be skipped
        fs::write(
            tmp.join("app/src/generated/package.json"),
            r#"{"dependencies":{"@boltffi/runtime":"*"}}"#,
        )
        .unwrap();
        // Host package.json with a stale @boltffi/runtime pin must trigger a warning
        fs::write(
            tmp.join("app/package.json"),
            r#"{"dependencies":{"@boltffi/runtime":"0.30.0"}}"#,
        )
        .unwrap();
        fs::write(
            tmp.join("pactum.toml"),
            "[[target]]\nlang = \"nodejs\"\nout = \"app/src/generated\"\n",
        )
        .unwrap();

        let report = build_doctor_report(&tmp, None);
        assert!(
            report
                .checks
                .iter()
                .any(|c| c.name == "wasm:@boltffi/runtime" && c.status == "warn" && c.detail.contains("0.30.0")),
            "expected stale @boltffi/runtime warning for nodejs out-only target: {report:?}"
        );

        // Pinning the expected version turns it into a pass
        fs::write(
            tmp.join("app/package.json"),
            format!(r#"{{"dependencies":{{"@boltffi/runtime":"{EXPECTED_BOLTFFI_VERSION}"}}}}"#),
        )
        .unwrap();
        let report_ok = build_doctor_report(&tmp, None);
        assert!(
            report_ok
                .checks
                .iter()
                .any(|c| c.name == "wasm:@boltffi/runtime" && c.status == "pass"),
            "expected @boltffi/runtime pass after pinning: {report_ok:?}"
        );

        let _ = fs::remove_dir_all(&tmp);
    }
}
