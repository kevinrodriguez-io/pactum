use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use clap::Args;
use serde::Deserialize;

use crate::check::{discover_pactum_crates, is_contract_crate_name};

pub(crate) const EXPECTED_BOLTFFI_VERSION: &str = "0.33.2";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize)]
struct Metadata {
    target_directory: String,
    workspace_root: String,
    packages: Vec<MetaPkg>,
}

#[derive(Deserialize)]
struct MetaPkg {
    name: String,
    manifest_path: String,
    targets: Vec<MetaTarget>,
}

#[derive(Deserialize)]
struct MetaTarget {
    name: String,
    kind: Vec<String>,
}

#[derive(Args, Debug, Clone)]
pub(crate) struct BindgenArgs {
    /// Target binding language (python|kotlin|swift|java|cs|wasm|ts|node)
    #[arg(long)]
    pub lang: Option<String>,
    /// Contract crate package name
    #[arg(long = "crate", short = 'p')]
    pub pkg: Option<String>,
    /// Output directory for generated bindings / package
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Separate output directory for compiled native library (C# cdylib destination; triggers `boltffi pack android` jniLibs build for Kotlin)
    #[arg(long = "lib-out")]
    pub lib_out: Option<PathBuf>,
    /// Config path (`boltffi.toml` for single target, or `pactum.toml` for `--all`)
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Workspace directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features to enable (in addition to `boltffi`)
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Build in release mode
    #[arg(long)]
    pub release: bool,
    /// Skip building/copying native library or Python wheel (sources only)
    #[arg(long = "no-copy-lib")]
    pub no_copy_lib: bool,
    /// Optional Python interpreter path for `--lang python` wheel builds
    #[arg(long)]
    pub python: Option<String>,
    /// Run every `[[target]]` configured in `pactum.toml`
    #[arg(long)]
    pub all: bool,
    /// Filter `--all` targets by language or crate name (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
}

struct SingleBindgenOpts {
    lang: String,
    pkg: Option<String>,
    out: Option<PathBuf>,
    lib_out: Option<PathBuf>,
    config: Option<PathBuf>,
    dir: PathBuf,
    extra_features: Vec<String>,
    release: bool,
    copy_lib: bool,
    python: Option<String>,
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn canonical_bindgen_lang(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "python" | "py" => Some("python"),
        "kotlin" | "kt" | "android" => Some("kotlin"),
        "swift" | "ios" | "apple" => Some("swift"),
        "java" | "jvm" => Some("java"),
        "cs" | "csharp" | "dotnet" => Some("cs"),
        "wasm" | "ts" | "typescript" | "node" | "nodejs" => Some("wasm"),
        _ => None,
    }
}

pub(crate) fn target_matches_filter(
    target: &crate::config::TargetConfig,
    only: &[String],
) -> bool {
    if only.is_empty() {
        return true;
    }
    let canonical_t = canonical_bindgen_lang(&target.lang).unwrap_or(target.lang.as_str());
    let lang_match = only.iter().any(|f| {
        f == &target.lang || canonical_bindgen_lang(f).is_some_and(|c| c == canonical_t)
    });
    let crate_match = target
        .crate_name
        .as_deref()
        .is_some_and(|c| only.iter().any(|f| f == &c.to_ascii_lowercase()));
    lang_match || crate_match
}

fn resolve_executable_path(base: &Path, exe: &str) -> Result<String, String> {
    if exe.contains('/') || exe.contains('\\') {
        let p = Path::new(exe);
        let resolved = if p.is_absolute() {
            p.to_path_buf()
        } else if base.is_absolute() {
            base.join(p)
        } else {
            env::current_dir()
                .map_err(|e| format!("failed to determine current directory: {e}"))?
                .join(base)
                .join(p)
        };
        Ok(resolved.to_string_lossy().to_string())
    } else {
        Ok(exe.to_string())
    }
}

fn resolve_boltffi_config(cfg_path: &Path) -> Result<(PathBuf, Option<PathBuf>), String> {
    let abs_cfg = if cfg_path.is_absolute() {
        cfg_path.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|e| format!("failed to determine current directory: {e}"))?
            .join(cfg_path)
    };
    if !abs_cfg.is_file() {
        return Err(format!("config file not found: {}", abs_cfg.display()));
    }
    let parent = abs_cfg
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("invalid config path {}", abs_cfg.display()))?
        .to_path_buf();
    if abs_cfg.file_name().and_then(|n| n.to_str()) == Some("boltffi.toml") {
        return Ok((parent, None));
    }
    let base_cfg = parent.join("boltffi.toml");
    if base_cfg.is_file() {
        return Ok((parent, Some(abs_cfg)));
    }
    Err(format!(
        "boltffi only reads `boltffi.toml` (or an overlay file alongside `boltffi.toml`); {} is not named `boltffi.toml` and no sibling {} exists",
        abs_cfg.display(),
        base_cfg.display()
    ))
}

fn detect_installed_android_architectures(dir: &Path) -> Vec<&'static str> {
    let Ok(out) = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .current_dir(dir)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let installed: Vec<&str> = std::str::from_utf8(&out.stdout)
        .unwrap_or("")
        .lines()
        .map(str::trim)
        .collect();
    [
        ("aarch64-linux-android", "arm64"),
        ("x86_64-linux-android", "x86_64"),
        ("armv7-linux-androideabi", "armv7"),
        ("i686-linux-android", "x86"),
    ]
    .into_iter()
    .filter(|(triple, _)| installed.contains(triple))
    .map(|(_, arch)| arch)
    .collect()
}

fn resolve_effective_out(
    dir: &Path,
    lang: &str,
    out: Option<&Path>,
    has_config: bool,
) -> Result<Option<PathBuf>, String> {
    if let Some(explicit) = out {
        return make_abs_dir(explicit).map(Some);
    }
    if has_config {
        return Ok(None);
    }
    make_abs_dir(&dir.join("generated").join(lang)).map(Some)
}

fn find_ancestor_node_modules_bins(roots: &[&Path]) -> Vec<PathBuf> {
    let mut bins = Vec::new();
    for root in roots {
        for ancestor in root.ancestors() {
            let candidate = ancestor.join("node_modules").join(".bin");
            if candidate.is_dir() && !bins.contains(&candidate) {
                bins.push(candidate);
            }
        }
    }
    bins
}

fn resolve_from_base(base: &Path, p: Option<&Path>) -> Option<PathBuf> {
    p.map(|path| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            base.join(path)
        }
    })
}

pub(crate) fn run_bindgen_args(args: BindgenArgs) -> Result<i32, String> {
    if args.all {
        let cfg_path = match args.config.as_deref() {
            Some(p) => p.to_path_buf(),
            None => args.dir.join("pactum.toml"),
        };
        let cfg = crate::config::load_pactum_config(&cfg_path)?;
        if cfg.targets.is_empty() {
            return Err(format!("{} defines no `[[target]]` entries", cfg_path.display()));
        }
        let base_dir = match args.config.as_deref() {
            Some(p) => match p.parent().filter(|parent| !parent.as_os_str().is_empty()) {
                Some(parent) => parent,
                None => Path::new("."),
            },
            None => args.dir.as_path(),
        };
        let only_filter: Vec<String> = args
            .only
            .iter()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        let mut ran = 0usize;
        for t in &cfg.targets {
            if !target_matches_filter(t, &only_filter) {
                continue;
            }
            let eff_dir = resolve_from_base(base_dir, t.dir.as_deref())
                .unwrap_or_else(|| base_dir.to_path_buf());
            let mut extra_features = t.features.clone();
            for f in &args.features {
                let trimmed = f.trim();
                if !trimmed.is_empty() && !extra_features.iter().any(|x| x == trimmed) {
                    extra_features.push(trimmed.to_string());
                }
            }
            let python = match (&args.python, &t.python) {
                (Some(cli_py), _) => Some(resolve_executable_path(Path::new("."), cli_py)?),
                (None, Some(cfg_py)) => Some(resolve_executable_path(base_dir, cfg_py)?),
                (None, None) => None,
            };
            run_single_bindgen(SingleBindgenOpts {
                lang: t.lang.clone(),
                pkg: t.crate_name.clone(),
                out: resolve_from_base(base_dir, t.out.as_deref()),
                lib_out: resolve_from_base(base_dir, t.lib_out.as_deref()),
                config: resolve_from_base(base_dir, t.config.as_deref()),
                dir: eff_dir,
                extra_features,
                release: t.release || args.release,
                copy_lib: !(t.no_copy_lib || args.no_copy_lib),
                python,
            })?;
            ran += 1;
        }
        if ran == 0 {
            return Err("no `[[target]]` entries matched `--only` filter".to_string());
        }
        println!("generated {ran} configured binding target(s)");
        return Ok(0);
    }

    let Some(lang_raw) = args.lang else {
        return Err("missing `--lang <lang>` (or pass `--all` with a `pactum.toml`)".to_string());
    };
    let mut extra_features: Vec<String> = Vec::new();
    for feat in args
        .features
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        if !extra_features.iter().any(|f| f == &feat) {
            extra_features.push(feat);
        }
    }

    let python = match args.python.as_deref() {
        Some(cli_py) => Some(resolve_executable_path(Path::new("."), cli_py)?),
        None => None,
    };

    run_single_bindgen(SingleBindgenOpts {
        lang: lang_raw.to_ascii_lowercase(),
        pkg: args.pkg,
        out: args.out,
        lib_out: args.lib_out,
        config: args.config,
        dir: args.dir,
        extra_features,
        release: args.release,
        copy_lib: !args.no_copy_lib,
        python,
    })
}

fn make_abs_dir(path: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(path).map_err(|e| format!("failed to create {}: {e}", path.display()))?;
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|e| format!("failed to determine current directory: {e}"))?
            .join(path)
    };
    Ok(fs::canonicalize(&joined).unwrap_or(joined))
}

fn ensure_boltffi_installed() -> Result<(), String> {
    if which_in_path("boltffi") {
        return Ok(());
    }
    Err(format!(
        "`boltffi` CLI is not on PATH. Install the pinned version with:\n  cargo install boltffi_cli --version {EXPECTED_BOLTFFI_VERSION}\nOr download the prebuilt binary from https://github.com/boltffi/boltffi/releases/tag/v{EXPECTED_BOLTFFI_VERSION}"
    ))
}

fn toml_escape_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

use heck::ToUpperCamelCase;

fn render_temp_boltffi_toml(
    pkg: &str,
    lib_name: &str,
    lang: &str,
    out: &Path,
    lib_out: Option<&Path>,
    android_archs: &[&str],
    release: bool,
) -> String {
    let out_str = toml_escape_path(out);
    let pascal = lib_name.to_upper_camel_case();
    let wasm_profile = if release { "release" } else { "debug" };
    match lang {
        "swift" => format!(
            "[package]\n\
             name = \"{lib_name}\"\n\
             crate = \"{pkg}\"\n\
             \n\
             [targets.apple]\n\
             enabled = true\n\
             output = \"{out_str}\"\n\
             \n\
             [targets.apple.swift]\n\
             module_name = \"{pascal}\"\n\
             output = \"{out_str}\"\n"
        ),
        "kotlin" => {
            let mut toml = format!(
                "[package]\n\
                 name = \"{lib_name}\"\n\
                 crate = \"{pkg}\"\n\
                 \n\
                 [targets.android]\n\
                 enabled = true\n\
                 output = \"{out_str}\"\n"
            );
            if !android_archs.is_empty() {
                let archs = android_archs
                    .iter()
                    .map(|a| format!("\"{a}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                toml.push_str(&format!("architectures = [{archs}]\n"));
            }
            toml.push_str(&format!(
                "\n\
                 [targets.android.kotlin]\n\
                 package = \"pactum.{lib_name}\"\n\
                 module_name = \"{pascal}\"\n\
                 library_name = \"{lib_name}\"\n\
                 output = \"{out_str}\"\n\
                 \n\
                 [targets.android.header]\n\
                 output = \"{out_str}/jni\"\n"
            ));
            if let Some(pack_out) = lib_out {
                let pack_str = toml_escape_path(pack_out);
                toml.push_str(&format!(
                    "\n\
                     [targets.android.pack]\n\
                     output = \"{pack_str}\"\n"
                ));
            }
            toml
        }
        "java" => format!(
            "[package]\n\
             name = \"{lib_name}\"\n\
             crate = \"{pkg}\"\n\
             \n\
             [targets.java]\n\
             package = \"pactum.{lib_name}\"\n\
             module_name = \"{pascal}\"\n\
             \n\
             [targets.java.jvm]\n\
             enabled = true\n\
             output = \"{out_str}\"\n"
        ),
        "cs" => format!(
            "[package]\n\
             name = \"{lib_name}\"\n\
             crate = \"{pkg}\"\n\
             \n\
             [targets.csharp]\n\
             enabled = true\n\
             namespace = \"Pactum.{pascal}\"\n\
             module_class = \"{pascal}\"\n\
             output = \"{out_str}\"\n"
        ),
        "python" => format!(
            "[package]\n\
             name = \"{lib_name}\"\n\
             crate = \"{pkg}\"\n\
             \n\
             [targets.python]\n\
             enabled = true\n\
             output = \"{out_str}\"\n\
             module_name = \"{lib_name}\"\n"
        ),
        "wasm" => format!(
            "[package]\n\
             name = \"{lib_name}\"\n\
             crate = \"{pkg}\"\n\
             \n\
             [targets.wasm]\n\
             enabled = true\n\
             profile = \"{wasm_profile}\"\n\
             output = \"{out_str}\"\n\
             \n\
             [targets.wasm.optimize]\n\
             enabled = {release}\n\
             level = \"z\"\n\
             strip_debug = true\n\
             on_missing = \"warn\"\n\
             \n\
             [targets.wasm.typescript]\n\
             output = \"{out_str}\"\n\
             module_name = \"{lib_name}\"\n\
             \n\
             [targets.wasm.npm]\n\
             package_name = \"{pkg}\"\n\
             output = \"{out_str}\"\n\
             targets = [\"bundler\", \"web\", \"nodejs\"]\n"
        ),
        _ => unreachable!("canonical_bindgen_lang already validated"),
    }
}

fn run_single_bindgen(opts: SingleBindgenOpts) -> Result<i32, String> {
    let Some(lang) = canonical_bindgen_lang(&opts.lang) else {
        return Err(format!(
            "unsupported bindgen language `{}` (expected python, kotlin, swift, java, cs, or wasm/ts/node)",
            opts.lang
        ));
    };

    ensure_boltffi_installed()?;

    let pkg = match opts.pkg {
        Some(p) => p,
        None => resolve_default_contract(&opts.dir)?,
    };

    let (target_dir, workspace_root, lib_name, manifest_path) = query_package_info(&opts.dir, &pkg)?;

    let mut boltffi_features = vec!["boltffi".to_string()];
    for f in &opts.extra_features {
        if f != "boltffi" {
            boltffi_features.push(f.clone());
        }
    }
    let features_arg = boltffi_features.join(",");

    let out = resolve_effective_out(&opts.dir, lang, opts.out.as_deref(), opts.config.is_some())?;

    let android_pack_out = if lang == "kotlin" && opts.copy_lib {
        opts.lib_out.as_deref().map(make_abs_dir).transpose()?
    } else {
        None
    };

    let (work_dir, overlay_cfg, _guard) = match opts.config {
        Some(cfg_path) => {
            let (parent, overlay) = resolve_boltffi_config(&cfg_path)?;
            (parent, overlay, None)
        }
        None => {
            let out_dir = out.as_deref().ok_or("missing output directory")?;
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            // Place the temporary `boltffi.toml` directory inside the Cargo workspace
            // (under `target/` when inside the workspace) so `boltffi pack` commands
            // that run `cargo metadata` from cwd can locate the workspace manifest.
            let tmp_parent = if target_dir.starts_with(&workspace_root) {
                target_dir.clone()
            } else {
                workspace_root.clone()
            };
            let tmp = tmp_parent.join(format!(
                ".pactum-boltffi-{}-{}-{id}",
                std::process::id(),
                lib_name
            ));
            fs::create_dir_all(&tmp)
                .map_err(|e| format!("failed to create temp config dir {}: {e}", tmp.display()))?;
            let android_archs = if android_pack_out.is_some() {
                detect_installed_android_architectures(&opts.dir)
            } else {
                Vec::new()
            };
            let toml = render_temp_boltffi_toml(
                &pkg,
                &lib_name,
                lang,
                out_dir,
                android_pack_out.as_deref(),
                &android_archs,
                opts.release,
            );
            fs::write(tmp.join("boltffi.toml"), toml)
                .map_err(|e| format!("failed to write temporary boltffi.toml: {e}"))?;
            (tmp.clone(), None, Some(TempDirGuard(tmp)))
        }
    };

    let manifest_str = manifest_path
        .to_str()
        .ok_or("non-UTF-8 manifest path")?;
    let out_str = out
        .as_deref()
        .map(|p| p.to_str().ok_or("non-UTF-8 output path"))
        .transpose()?;

    let mut cmd = Command::new("boltffi");
    cmd.current_dir(&work_dir).args([
        "--cargo-arg",
        "--manifest-path",
        "--cargo-arg",
        manifest_str,
        "--cargo-arg",
        "--features",
        "--cargo-arg",
        &features_arg,
    ]);
    if let Some(overlay) = overlay_cfg.as_deref() {
        let overlay_str = overlay.to_str().ok_or("non-UTF-8 overlay config path")?;
        cmd.args(["--overlay", overlay_str]);
    }

    match lang {
        "wasm" => {
            let mut bin_roots: Vec<&Path> = vec![&opts.dir, &work_dir];
            if let Some(out_dir) = out.as_deref() {
                bin_roots.insert(0, out_dir);
            }
            let bins = find_ancestor_node_modules_bins(&bin_roots);
            if !bins.is_empty() {
                let mut paths = bins;
                if let Some(existing) = env::var_os("PATH") {
                    paths.extend(env::split_paths(&existing));
                }
                if let Ok(joined) = env::join_paths(paths) {
                    cmd.env("PATH", joined);
                }
            }
            cmd.args(["pack", "wasm"]);
            if opts.release {
                cmd.arg("--release");
            }
        }
        "python" => {
            if opts.copy_lib {
                cmd.args(["pack", "python"]);
                if opts.release {
                    cmd.arg("--release");
                }
                if let Some(py) = opts.python.as_deref() {
                    let py_arg = resolve_executable_path(Path::new("."), py)?;
                    cmd.args(["--python", &py_arg]);
                }
            } else {
                cmd.args(["generate", "python"]);
                if let Some(out_str) = out_str {
                    cmd.args(["--output", out_str]);
                }
            }
        }
        "swift" => {
            cmd.args(["generate", "swift"]);
            if let Some(out_str) = out_str {
                cmd.args(["--output", out_str]);
            }
        }
        "kotlin" => {
            if android_pack_out.is_some() {
                cmd.args(["pack", "android"]);
                if opts.release {
                    cmd.arg("--release");
                }
            } else {
                cmd.args(["generate", "kotlin"]);
                if let Some(out_str) = out_str {
                    cmd.args(["--output", out_str]);
                }
            }
        }
        "java" => {
            cmd.args(["generate", "java"]);
            if let Some(out_str) = out_str {
                cmd.args(["--output", out_str]);
            }
        }
        "cs" => {
            cmd.args(["generate", "csharp"]);
            if let Some(out_str) = out_str {
                cmd.args(["--output", out_str]);
            }
        }
        _ => unreachable!(),
    }

    let status = cmd
        .status()
        .map_err(|e| format!("failed to invoke `boltffi`: {e}"))?;
    if !status.success() {
        return Err(format!("`boltffi` failed for `{pkg}` ({lang})"));
    }

    if lang == "swift" {
        if let Some(out_dir) = out.as_deref() {
            if out_dir.join("boltffi.h").is_file() {
                let ffi_mod = format!("{}FFI", lib_name.to_upper_camel_case());
                let modulemap =
                    format!("module {ffi_mod} {{\n    header \"boltffi.h\"\n    export *\n}}\n");
                let modulemap_path = out_dir.join("module.modulemap");
                fs::write(&modulemap_path, modulemap)
                    .map_err(|e| format!("failed to write {}: {e}", modulemap_path.display()))?;
            }
        }
    }

    if lang == "cs" && opts.copy_lib {
        let mut build_cmd = Command::new("cargo");
        build_cmd
            .args([
                "build",
                "--manifest-path",
                manifest_str,
                "--features",
                &features_arg,
            ])
            .current_dir(&opts.dir);
        if opts.release {
            build_cmd.arg("--release");
        }
        let build_status = build_cmd
            .status()
            .map_err(|e| format!("failed to run cargo build for C# cdylib: {e}"))?;
        if !build_status.success() {
            return Err(format!(
                "cargo build -p {pkg} --features {features_arg} failed"
            ));
        }
        let profile_dir = target_dir.join(if opts.release { "release" } else { "debug" });
        let cdylib = find_cdylib(&profile_dir, &lib_name)?;
        let lib_dest_dir = make_abs_dir(
            opts.lib_out
                .as_deref()
                .or(out.as_deref())
                .unwrap_or(&work_dir),
        )?;
        let dest = lib_dest_dir.join(cdylib.file_name().ok_or("missing cdylib file name")?);
        fs::copy(&cdylib, &dest).map_err(|e| {
            format!("failed to copy {} -> {}: {e}", cdylib.display(), dest.display())
        })?;
    }

    match out {
        Some(ref out_dir) => println!("generated {lang} bindings (BoltFFI) -> {}", out_dir.display()),
        None => println!("generated {lang} bindings (BoltFFI) via {}", work_dir.display()),
    }
    Ok(0)
}

fn resolve_default_contract(dir: &Path) -> Result<String, String> {
    let contracts: Vec<String> = discover_pactum_crates(dir)?
        .into_iter()
        .filter(|c| is_contract_crate_name(c))
        .collect();
    match contracts.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err("no contract crate found; specify `--crate <pkg>`".to_string()),
        many => Err(format!(
            "multiple contract crates found ({}); specify `--crate <pkg>`",
            many.join(", ")
        )),
    }
}

fn query_package_info(dir: &Path, pkg: &str) -> Result<(PathBuf, PathBuf, String, PathBuf), String> {
    let out = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("failed to run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let meta: Metadata =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("invalid cargo metadata: {e}"))?;
    let p = meta
        .packages
        .into_iter()
        .find(|p| p.name == pkg)
        .ok_or_else(|| format!("package `{pkg}` not found in workspace"))?;
    let target = p
        .targets
        .into_iter()
        .find(|t| t.kind.iter().any(|k| k == "cdylib" || k == "lib" || k == "rlib"))
        .ok_or_else(|| format!("package `{pkg}` has no library target"))?;
    Ok((
        PathBuf::from(meta.target_directory),
        PathBuf::from(meta.workspace_root),
        target.name.replace('-', "_"),
        PathBuf::from(p.manifest_path),
    ))
}

fn find_cdylib(profile_dir: &Path, lib_name: &str) -> Result<PathBuf, String> {
    let candidates = [
        format!("lib{lib_name}.dylib"),
        format!("lib{lib_name}.so"),
        format!("{lib_name}.dll"),
    ];
    for c in candidates {
        let p = profile_dir.join(&c);
        if p.exists() {
            return Ok(p);
        }
    }
    Err(format!(
        "built cdylib for `{lib_name}` not found in {}",
        profile_dir.display()
    ))
}

pub(crate) fn which_in_path(bin: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    let has_ext = Path::new(bin).extension().is_some();
    env::split_paths(&paths).any(|p| {
        if p.join(bin).is_file() {
            return true;
        }
        if cfg!(windows) && !has_ext {
            return p.join(format!("{bin}.exe")).is_file()
                || p.join(format!("{bin}.cmd")).is_file();
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_supported_boltffi_languages() {
        assert_eq!(canonical_bindgen_lang("python"), Some("python"));
        assert_eq!(canonical_bindgen_lang("py"), Some("python"));
        assert_eq!(canonical_bindgen_lang("kotlin"), Some("kotlin"));
        assert_eq!(canonical_bindgen_lang("swift"), Some("swift"));
        assert_eq!(canonical_bindgen_lang("java"), Some("java"));
        assert_eq!(canonical_bindgen_lang("cs"), Some("cs"));
        assert_eq!(canonical_bindgen_lang("csharp"), Some("cs"));
        assert_eq!(canonical_bindgen_lang("wasm"), Some("wasm"));
        assert_eq!(canonical_bindgen_lang("ts"), Some("wasm"));
        assert_eq!(canonical_bindgen_lang("node"), Some("wasm"));
        assert_eq!(canonical_bindgen_lang("go"), None);
        assert_eq!(canonical_bindgen_lang("napi"), None);
    }

    #[test]
    fn renders_valid_temp_boltffi_configs_for_all_targets() {
        for lang in ["swift", "kotlin", "java", "cs", "python", "wasm"] {
            let rendered = render_temp_boltffi_toml(
                "todos-contract",
                "todos_contract",
                lang,
                Path::new("/tmp/out"),
                None,
                &[],
                true,
            );
            assert!(
                rendered.parse::<toml_edit::DocumentMut>().is_ok(),
                "invalid TOML for {lang}:\n{rendered}"
            );
            assert!(rendered.contains("name = \"todos_contract\""));
            assert!(rendered.contains("crate = \"todos-contract\""));
        }

        let kotlin_packed = render_temp_boltffi_toml(
            "peer-chat-contract",
            "peer_chat_contract",
            "kotlin",
            Path::new("/tmp/java"),
            Some(Path::new("/tmp/jniLibs")),
            &["arm64", "x86_64"],
            false,
        );
        assert!(kotlin_packed.parse::<toml_edit::DocumentMut>().is_ok());
        assert!(kotlin_packed.contains("library_name = \"peer_chat_contract\""));
        assert!(kotlin_packed.contains("architectures = [\"arm64\", \"x86_64\"]"));
        assert!(kotlin_packed.contains("[targets.android.header]\noutput = \"/tmp/java/jni\""));
        assert!(kotlin_packed.contains("[targets.android.pack]\noutput = \"/tmp/jniLibs\""));
    }

    #[test]
    fn resolves_python_executable_paths_against_base_dir() {
        let base = env::temp_dir()
            .join("workspace")
            .join("examples")
            .join("todos");
        let abs_py = env::temp_dir().join("python3");
        let abs_py_str = abs_py.to_string_lossy().to_string();
        assert_eq!(
            resolve_executable_path(&base, "python3").unwrap(),
            "python3"
        );
        assert_eq!(
            resolve_executable_path(&base, &abs_py_str).unwrap(),
            abs_py_str
        );
        assert_eq!(
            resolve_executable_path(&base, "backend/.venv/bin/python").unwrap(),
            base.join("backend/.venv/bin/python")
                .to_string_lossy()
                .to_string()
        );
    }

    #[test]
    fn resolves_boltffi_config_exact_overlay_and_errors() {
        let tmp = env::temp_dir().join(format!("pactum-cfg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        // Missing file errors cleanly
        let missing = resolve_boltffi_config(&tmp.join("boltffi.toml")).unwrap_err();
        assert!(missing.contains("config file not found"), "got: {missing}");

        // Standalone custom filename without sibling boltffi.toml errors clearly
        let custom = tmp.join("boltffi.release.toml");
        fs::write(&custom, "[package]\nname = \"demo\"\n").unwrap();
        let err = resolve_boltffi_config(&custom).unwrap_err();
        assert!(err.contains("no sibling"), "got: {err}");

        // Standard boltffi.toml runs in parent with no overlay
        let base_cfg = tmp.join("boltffi.toml");
        fs::write(&base_cfg, "[package]\nname = \"demo\"\n").unwrap();
        let (dir, overlay) = resolve_boltffi_config(&base_cfg).unwrap();
        assert_eq!(dir, tmp);
        assert_eq!(overlay, None);

        // Custom filename alongside boltffi.toml passes --overlay
        let (dir, overlay) = resolve_boltffi_config(&custom).unwrap();
        assert_eq!(dir, tmp);
        assert_eq!(overlay, Some(custom));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn config_without_out_skips_default_generated_dir_fallback() {
        let tmp = env::temp_dir().join(format!("pactum-out-fallback-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let with_cfg = resolve_effective_out(&tmp, "swift", None, true).unwrap();
        assert_eq!(with_cfg, None);
        assert!(!tmp.join("generated").exists());

        let without_cfg = resolve_effective_out(&tmp, "swift", None, false).unwrap();
        let expected = fs::canonicalize(tmp.join("generated").join("swift")).unwrap();
        assert_eq!(without_cfg, Some(expected));
        assert!(tmp.join("generated").join("swift").is_dir());

        let _ = fs::remove_dir_all(&tmp);
    }
}
