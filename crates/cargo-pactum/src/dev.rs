use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use clap::Args;

use crate::bindgen::{run_bindgen_args, target_matches_filter, BindgenArgs};
use crate::check::{discover_pactum_crates, find_crate_dir, run_check_args, CheckArgs};
use crate::config::{load_optional_pactum_config, load_pactum_config, ArtifactConfig, PactumConfig};
use crate::diff::{
    run_openapi_args, run_schema_args, run_typescript_args, OpenapiArgs, SchemaArgs, TypescriptArgs,
};
use crate::idl::{run_idl_args, IdlArgs};

#[derive(Args, Debug, Clone)]
pub(crate) struct DevArgs {
    /// Workspace or crate directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Optional explicit path to `pactum.toml`
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Only run `check` and regenerate `[[artifact]]` entries (skip `[[target]]` bindgens)
    #[arg(long = "artifacts-only")]
    pub artifacts_only: bool,
    /// Filter `[[artifact]]` (by kind or crate) and `[[target]]` (by lang or crate)
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
    /// Skip `cargo pactum check` on each sync cycle
    #[arg(long = "no-check")]
    pub no_check: bool,
    /// File polling interval in milliseconds (minimum 50ms)
    #[arg(long = "poll-ms", default_value_t = 300)]
    pub poll_ms: u64,
    /// Run a single sync pass and exit (useful for CI and scripts)
    #[arg(long)]
    pub once: bool,
    /// Pass `--offline` to Cargo when extracting IDL/schemas
    #[arg(long)]
    pub offline: bool,
}

type WatchFingerprint = BTreeMap<PathBuf, (u64, Option<SystemTime>)>;

fn resolve_from_base(base: &Path, p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        base.join(p)
    }
}

fn record_file(out: &mut WatchFingerprint, path: &Path) {
    if let Ok(meta) = fs::metadata(path) {
        if meta.is_file() {
            out.insert(path.to_path_buf(), (meta.len(), meta.modified().ok()));
        }
    }
}

fn record_rs_dir(out: &mut WatchFingerprint, dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            record_rs_dir(out, &path);
        } else if path.extension().is_some_and(|e| e == "rs") {
            record_file(out, &path);
        }
    }
}

pub(crate) fn collect_watch_fingerprint(
    dir: &Path,
    cfg_override: Option<&Path>,
) -> WatchFingerprint {
    let mut fp = WatchFingerprint::new();
    record_file(&mut fp, &dir.join("Cargo.toml"));
    let cfg_path = cfg_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dir.join("pactum.toml"));
    record_file(&mut fp, &cfg_path);

    if let Ok(crates) = discover_pactum_crates(dir) {
        for pkg in crates {
            if let Some(crate_dir) = find_crate_dir(dir, &pkg) {
                record_file(&mut fp, &crate_dir.join("Cargo.toml"));
                record_file(&mut fp, &crate_dir.join("build.rs"));
                record_rs_dir(&mut fp, &crate_dir.join("src"));
            }
        }
    }
    fp
}

fn artifact_matches_filter(art: &ArtifactConfig, only: &[String]) -> bool {
    if only.is_empty() {
        return true;
    }
    let kind_match = only.iter().any(|f| f == &art.kind);
    let crate_match = art
        .crate_name
        .as_deref()
        .is_some_and(|c| only.iter().any(|f| f == &c.to_ascii_lowercase()));
    kind_match || crate_match
}

fn render_artifact(
    art: &ArtifactConfig,
    base_dir: &Path,
    default_dir: &Path,
    offline: bool,
) -> Result<(), String> {
    let eff_dir = art
        .dir
        .as_deref()
        .map(|d| resolve_from_base(base_dir, d))
        .unwrap_or_else(|| default_dir.to_path_buf());
    let out_path = resolve_from_base(base_dir, &art.out)
        .to_string_lossy()
        .to_string();

    let code = match art.kind.as_str() {
        "idl" => run_idl_args(IdlArgs {
            crate_name: art.crate_name.clone(),
            dir: eff_dir,
            features: art.features.clone(),
            out: Some(out_path),
            offline,
            no_cache: false,
        })?,
        "json-schema" | "agent-tools" => run_schema_args(SchemaArgs {
            idl: None,
            format: art.kind.clone(),
            crate_name: art.crate_name.clone(),
            dir: eff_dir,
            features: art.features.clone(),
            offline,
            out: Some(out_path),
        })?,
        "typescript" | "typescript-client" => run_typescript_args(TypescriptArgs {
            idl: None,
            crate_name: art.crate_name.clone(),
            dir: eff_dir,
            features: art.features.clone(),
            offline,
            client: art.kind == "typescript-client",
            types_import: art.types_import.clone(),
            runtime_import: art.runtime_import.clone(),
            out: Some(out_path),
        })?,
        "openapi" => {
            let routes = art
                .routes
                .as_deref()
                .map(|r| resolve_from_base(base_dir, r).to_string_lossy().to_string());
            run_openapi_args(OpenapiArgs {
                idl: None,
                routes,
                crate_name: art.crate_name.clone(),
                dir: eff_dir,
                features: art.features.clone(),
                offline,
                out: Some(out_path),
            })?
        }
        other => return Err(format!("unsupported artifact kind `{other}`")),
    };

    if code != 0 {
        return Err(format!("artifact `{}` exited with code {code}", art.kind));
    }
    Ok(())
}

pub(crate) fn run_sync_pass(args: &DevArgs) -> Result<(), String> {
    let cfg: Option<PactumConfig> = match args.config.as_deref() {
        Some(p) => Some(load_pactum_config(p)?),
        None => load_optional_pactum_config(&args.dir)?,
    };
    let base_dir = args
        .config
        .as_deref()
        .and_then(|p| p.parent().filter(|parent| !parent.as_os_str().is_empty()))
        .unwrap_or(&args.dir);

    if !args.no_check {
        let code = run_check_args(CheckArgs {
            dir: args.dir.clone(),
            skill: None,
            packages: Vec::new(),
        })?;
        if code != 0 {
            return Err(format!("`cargo pactum check` failed with exit code {code}"));
        }
    }

    let only_filter: Vec<String> = args
        .only
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    if let Some(cfg) = cfg {
        let mut rendered = 0usize;
        for art in &cfg.artifacts {
            if !artifact_matches_filter(art, &only_filter) {
                continue;
            }
            render_artifact(art, base_dir, &args.dir, args.offline)?;
            rendered += 1;
        }
        if rendered > 0 {
            println!("synced {rendered} configured artifact(s)");
        }

        if !args.artifacts_only && !cfg.targets.is_empty() {
            let matching_target = cfg
                .targets
                .iter()
                .any(|t| target_matches_filter(t, &only_filter));
            if matching_target {
                let code = run_bindgen_args(BindgenArgs {
                    lang: None,
                    pkg: None,
                    out: None,
                    lib_out: None,
                    config: args.config.clone(),
                    dir: args.dir.clone(),
                    features: Vec::new(),
                    release: false,
                    no_copy_lib: false,
                    python: None,
                    all: true,
                    only: args.only.clone(),
                })?;
                if code != 0 {
                    return Err(format!("`cargo pactum bindgen --all` failed with code {code}"));
                }
            }
        }
    }

    Ok(())
}

pub(crate) fn run_dev_args(args: DevArgs) -> Result<i32, String> {
    if args.once {
        run_sync_pass(&args)?;
        return Ok(0);
    }

    let poll = Duration::from_millis(args.poll_ms.max(50));
    println!(
        "watching contract/logic crates in {} (poll {}ms, Ctrl+C to stop)...",
        args.dir.display(),
        poll.as_millis()
    );

    if let Err(err) = run_sync_pass(&args) {
        eprintln!("dev sync error: {err}");
    } else {
        println!("dev sync complete; waiting for changes...");
    }

    let mut last_fp = collect_watch_fingerprint(&args.dir, args.config.as_deref());
    loop {
        thread::sleep(poll);
        let next_fp = collect_watch_fingerprint(&args.dir, args.config.as_deref());
        if next_fp == last_fp {
            continue;
        }
        // Debounce rapid multi-file saves by waiting one quiet poll interval.
        let mut settled_fp = next_fp;
        loop {
            thread::sleep(poll);
            let probe = collect_watch_fingerprint(&args.dir, args.config.as_deref());
            if probe == settled_fp {
                break;
            }
            settled_fp = probe;
        }
        last_fp = settled_fp;
        println!("change detected; syncing...");
        if let Err(err) = run_sync_pass(&args) {
            eprintln!("dev sync error: {err}");
        } else {
            println!("dev sync complete; waiting for changes...");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_fingerprint_detects_rust_file_edits() {
        let base = std::env::temp_dir().join(format!("pactum-dev-fp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("src")).unwrap();
        fs::write(
            base.join("Cargo.toml"),
            "[package]\nname = \"demo-contract\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(base.join("src/lib.rs"), "pub fn a() {}\n").unwrap();

        let fp1 = collect_watch_fingerprint(&base, None);
        assert!(fp1.contains_key(&base.join("src/lib.rs")));

        fs::write(base.join("src/lib.rs"), "pub fn a() {}\npub fn b() {}\n").unwrap();
        let fp2 = collect_watch_fingerprint(&base, None);
        assert_ne!(fp1, fp2);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn dev_once_artifacts_only_renders_configured_artifacts_offline() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let tmp = std::env::temp_dir().join(format!("pactum-dev-once-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let cfg_path = tmp.join("pactum.toml");
        fs::write(
            &cfg_path,
            r#"
[[artifact]]
kind = "idl"
crate = "todos-contract"
out = "out/todos.idl.json"

[[artifact]]
kind = "typescript-client"
crate = "todos-contract"
out = "out/todos.client.ts"

[[artifact]]
kind = "openapi"
crate = "todos-contract"
out = "out/todos.openapi.json"
"#,
        )
        .unwrap();

        let code = run_dev_args(DevArgs {
            dir: repo_root.to_path_buf(),
            config: Some(cfg_path),
            artifacts_only: true,
            only: Vec::new(),
            no_check: true,
            poll_ms: 100,
            once: true,
            offline: true,
        })
        .unwrap();
        assert_eq!(code, 0);
        assert!(tmp.join("out/todos.idl.json").is_file());
        assert!(tmp.join("out/todos.client.ts").is_file());
        assert!(tmp.join("out/todos.openapi.json").is_file());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn target_filter_matches_language_aliases_and_crate_names() {
        let wasm_target = crate::config::TargetConfig {
            lang: "wasm".into(),
            crate_name: Some("todos-contract".into()),
            ..Default::default()
        };
        let cs_target = crate::config::TargetConfig {
            lang: "cs".into(),
            crate_name: Some("kanban-contract".into()),
            ..Default::default()
        };
        let py_target = crate::config::TargetConfig {
            lang: "python".into(),
            crate_name: Some("todos-contract".into()),
            ..Default::default()
        };

        for alias in ["wasm", "ts", "typescript", "node", "nodejs", "todos-contract"] {
            assert!(
                target_matches_filter(&wasm_target, &[alias.to_string()]),
                "expected wasm target to match `{alias}`"
            );
        }
        for alias in ["cs", "csharp", "dotnet", "kanban-contract"] {
            assert!(
                target_matches_filter(&cs_target, &[alias.to_string()]),
                "expected cs target to match `{alias}`"
            );
        }
        assert!(target_matches_filter(&py_target, &["py".to_string()]));
        assert!(!target_matches_filter(&wasm_target, &["py".to_string()]));
    }
}
