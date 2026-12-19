use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::check::{discover_pactum_crates, is_contract_crate_name};

#[derive(Deserialize)]
struct Metadata {
    target_directory: String,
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

use clap::Args;

#[derive(Args, Debug, Clone)]
pub(crate) struct BindgenArgs {
    /// Target binding language (python|kotlin|swift|wasm|node|go|cs)
    #[arg(long)]
    pub lang: Option<String>,
    /// Contract or NAPI crate package name
    #[arg(long = "crate", short = 'p')]
    pub pkg: Option<String>,
    /// Output directory for generated bindings
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Separate output directory for compiled native library (defaults to `--out`)
    #[arg(long = "lib-out")]
    pub lib_out: Option<PathBuf>,
    /// Config path (`ubrn.config.yaml` for `--lang wasm`, or `pactum.toml` for `--all`)
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Workspace directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features to enable
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Build in release mode
    #[arg(long)]
    pub release: bool,
    /// Skip copying compiled native library next to generated bindings
    #[arg(long = "no-copy-lib")]
    pub no_copy_lib: bool,
    /// Pass `--no-format` to external bindgen drivers (e.g. `uniffi-bindgen-cs`)
    #[arg(long = "no-format")]
    pub no_format: bool,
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
    no_format: bool,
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
            if !only_filter.is_empty() {
                let lang_match = only_filter.iter().any(|f| f == &t.lang);
                let crate_match = t
                    .crate_name
                    .as_deref()
                    .is_some_and(|c| only_filter.iter().any(|f| f == &c.to_ascii_lowercase()));
                if !lang_match && !crate_match {
                    continue;
                }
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
            run_single_bindgen(SingleBindgenOpts {
                lang: t.lang.clone(),
                pkg: t.crate_name.clone(),
                out: resolve_from_base(base_dir, t.out.as_deref()),
                lib_out: resolve_from_base(base_dir, t.lib_out.as_deref()),
                config: t.config.clone(),
                dir: eff_dir,
                extra_features,
                release: t.release || args.release,
                copy_lib: !(t.no_copy_lib || args.no_copy_lib),
                no_format: t.no_format || args.no_format,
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
        no_format: args.no_format,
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

fn run_single_bindgen(opts: SingleBindgenOpts) -> Result<i32, String> {
    let lang = opts.lang;
    let crate_name = opts.pkg;
    let out_dir = opts.out;
    let lib_out_dir = opts.lib_out;
    let config_path = opts.config;
    let dir = opts.dir;
    let release = opts.release;
    let copy_lib = opts.copy_lib;
    let no_format = opts.no_format;
    let extra_features = opts.extra_features;

    if lang == "wasm" || lang == "wasm2" {
        return run_wasm_bindgen(&dir, config_path.as_deref(), release);
    }

    let pkg = match crate_name {
        Some(p) => p,
        None => resolve_default_contract(&dir, &lang)?,
    };

    let (target_dir, lib_name, pkg_dir) = query_package_info(&dir, &pkg)?;

    if lang == "node" || lang == "napi" {
        return run_node_bindgen(
            &dir,
            &pkg,
            &lib_name,
            &target_dir,
            out_dir.as_deref().unwrap_or(&pkg_dir),
            release,
            &extra_features,
        );
    }

    let mut uniffi_features = vec!["uniffi".to_string()];
    for f in &extra_features {
        if f != "uniffi" {
            uniffi_features.push(f.clone());
        }
    }
    let features_arg = uniffi_features.join(",");

    let mut build_cmd = Command::new("cargo");
    build_cmd
        .args(["build", "-p", &pkg, "--features", &features_arg])
        .current_dir(&dir);
    if release {
        build_cmd.arg("--release");
    }
    let build_status = build_cmd
        .status()
        .map_err(|e| format!("failed to run cargo build: {e}"))?;
    if !build_status.success() {
        return Err(format!("cargo build -p {pkg} --features {features_arg} failed"));
    }

    let profile_dir = target_dir.join(if release { "release" } else { "debug" });
    let cdylib = find_cdylib(&profile_dir, &lib_name)?;
    let out = make_abs_dir(&out_dir.unwrap_or_else(|| dir.join("generated").join(&lang)))?;

    let self_exe = env::current_exe().map_err(|e| format!("failed to locate current exe: {e}"))?;

    match lang.as_str() {
        "python" | "kotlin" => {
            let status = Command::new(&self_exe)
                .env("PACTUM_INTERNAL_UNIFFI", "main")
                .args([
                    "generate",
                    "--language",
                    &lang,
                    "--crate",
                    &lib_name,
                    "--out-dir",
                    out.to_str().ok_or("non-UTF-8 output path")?,
                    cdylib.to_str().ok_or("non-UTF-8 cdylib path")?,
                ])
                .status()
                .map_err(|e| format!("failed to invoke built-in uniffi-bindgen: {e}"))?;
            if !status.success() {
                return Err(format!("uniffi-bindgen ({lang}) failed"));
            }
            if lang == "python" && copy_lib {
                let lib_dest_dir = make_abs_dir(lib_out_dir.as_deref().unwrap_or(&out))?;
                let dest = lib_dest_dir.join(cdylib.file_name().ok_or("missing cdylib file name")?);
                fs::copy(&cdylib, &dest)
                    .map_err(|e| format!("failed to copy {} -> {}: {e}", cdylib.display(), dest.display()))?;
            }
        }
        "swift" => {
            let status = Command::new(&self_exe)
                .env("PACTUM_INTERNAL_UNIFFI", "swift")
                .args([
                    "--swift-sources",
                    "--headers",
                    cdylib.to_str().ok_or("non-UTF-8 cdylib path")?,
                    out.to_str().ok_or("non-UTF-8 output path")?,
                ])
                .status()
                .map_err(|e| format!("failed to invoke built-in uniffi-bindgen-swift: {e}"))?;
            if !status.success() {
                return Err("uniffi-bindgen-swift failed".to_string());
            }
        }
        "go" => {
            run_external_bindgen(
                &dir,
                "uniffi-bindgen-go",
                "https://github.com/NordSecurity/uniffi-bindgen-go",
                "v0.7.1+v0.31.0",
                &[
                    "--crate",
                    &lib_name,
                    "--out-dir",
                    out.to_str().ok_or("non-UTF-8 output path")?,
                    cdylib.to_str().ok_or("non-UTF-8 cdylib path")?,
                ],
            )?;
        }
        "cs" | "csharp" => {
            let out_str = out.to_str().ok_or("non-UTF-8 output path")?;
            let cdylib_str = cdylib.to_str().ok_or("non-UTF-8 cdylib path")?;
            let mut cs_args = vec!["--library", "--crate", &lib_name];
            if no_format {
                cs_args.push("--no-format");
            }
            cs_args.extend(["--out-dir", out_str, cdylib_str]);
            run_external_bindgen(
                &dir,
                "uniffi-bindgen-cs",
                "https://github.com/NordSecurity/uniffi-bindgen-cs",
                "v0.11.1+v0.31.0",
                &cs_args,
            )?;
            if copy_lib {
                let lib_dest_dir = make_abs_dir(lib_out_dir.as_deref().unwrap_or(&out))?;
                let dest = lib_dest_dir.join(cdylib.file_name().ok_or("missing cdylib file name")?);
                fs::copy(&cdylib, &dest)
                    .map_err(|e| format!("failed to copy {} -> {}: {e}", cdylib.display(), dest.display()))?;
            }
        }
        other => {
            return Err(format!(
                "unsupported bindgen language `{other}` (expected python, kotlin, swift, wasm, node, go, or cs)"
            ))
        }
    }

    println!("generated {lang} bindings -> {}", out.display());
    Ok(0)
}

fn resolve_default_contract(dir: &Path, lang: &str) -> Result<String, String> {
    if lang == "node" || lang == "napi" {
        let manifest = fs::read_to_string(dir.join("Cargo.toml"))
            .map_err(|e| format!("failed to read Cargo.toml: {e}"))?;
        if let Ok(member_dirs) = crate::check::expand_workspace_member_dirs(dir, &manifest) {
            for member_dir in member_dirs {
                if let Ok(c) = fs::read_to_string(member_dir.join("Cargo.toml")) {
                    if let Some(name) = crate::check::extract_package_name(&c) {
                        if name.ends_with("-node") {
                            return Ok(name);
                        }
                    }
                }
            }
        }
    }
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

fn query_package_info(dir: &Path, pkg: &str) -> Result<(PathBuf, String, PathBuf), String> {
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
    let pkg_dir = Path::new(&p.manifest_path)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dir.to_path_buf());
    Ok((
        PathBuf::from(meta.target_directory),
        target.name.replace('-', "_"),
        pkg_dir,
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

fn extract_ubrn_ts_dir(yaml: &str) -> PathBuf {
    let mut in_wasm2 = false;
    for raw_line in yaml.lines() {
        let no_comment = raw_line.split('#').next().unwrap_or("");
        let trimmed = no_comment.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = raw_line.len() - raw_line.trim_start_matches([' ', '\t']).len();
        if indent == 0 {
            in_wasm2 = trimmed == "wasm2:" || trimmed.starts_with("wasm2:");
            continue;
        }
        if in_wasm2 && indent <= 4 {
            if let Some(rest) = trimmed.strip_prefix("ts:") {
                let cleaned = rest.trim().trim_matches('"').trim_matches('\'').trim();
                if !cleaned.is_empty() {
                    return PathBuf::from(cleaned);
                }
            }
        }
    }
    PathBuf::from("src/generated")
}

fn run_wasm_bindgen(dir: &Path, config: Option<&Path>, release: bool) -> Result<i32, String> {
    let cfg = config
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("ubrn.config.yaml"));
    let mut cmd = Command::new("npx");
    cmd.args(["ubrn", "build", "wasm2", "--config", cfg.to_str().ok_or("non-UTF-8 config path")?])
        .current_dir(dir);
    if release {
        cmd.args(["--profile", "wasm"]);
    }
    let status = cmd
        .status()
        .map_err(|e| format!("failed to run `npx ubrn`: {e}"))?;
    if !status.success() {
        return Err("`npx ubrn build wasm2` failed".to_string());
    }
    if release && which_in_path("wasm-opt") {
        let cfg_file = if cfg.is_absolute() {
            cfg.clone()
        } else {
            dir.join(&cfg)
        };
        let ts_rel = fs::read_to_string(&cfg_file)
            .map(|y| extract_ubrn_ts_dir(&y))
            .unwrap_or_else(|_| PathBuf::from("src/generated"));
        let gen_dir = if ts_rel.is_absolute() {
            ts_rel
        } else {
            dir.join(ts_rel)
        };
        if let Ok(entries) = fs::read_dir(&gen_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "wasm") {
                    let opt = path.with_extension("wasm.opt");
                    let st = Command::new("wasm-opt")
                        .args([
                            "-Oz",
                            "--enable-bulk-memory",
                            "--enable-sign-ext",
                            "--enable-nontrapping-float-to-int",
                        ])
                        .arg(&path)
                        .arg("-o")
                        .arg(&opt)
                        .status();
                    if st.is_ok_and(|s| s.success()) {
                        let _ = fs::rename(&opt, &path);
                    } else {
                        let _ = fs::remove_file(&opt);
                    }
                }
            }
        }
    }
    println!("generated wasm2 bindings");
    Ok(0)
}

fn node_addon_suffix(os: &str, arch: &str) -> String {
    let node_arch = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        other => other,
    };
    match os {
        "linux" => format!("{os}-{node_arch}-gnu.node"),
        "win32" => format!("{os}-{node_arch}-msvc.node"),
        _ => format!("{os}-{node_arch}.node"),
    }
}

fn run_node_bindgen(
    dir: &Path,
    pkg: &str,
    lib_name: &str,
    target_dir: &Path,
    out_dir: &Path,
    release: bool,
    extra_features: &[String],
) -> Result<i32, String> {
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "-p", pkg]).current_dir(dir);
    if !extra_features.is_empty() {
        cmd.args(["--features", &extra_features.join(",")]);
    }
    if release {
        cmd.arg("--release");
    }
    let status = cmd
        .status()
        .map_err(|e| format!("failed to build Node NAPI crate `{pkg}`: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build -p {pkg} failed"));
    }
    let profile_dir = target_dir.join(if release { "release" } else { "debug" });
    let cdylib = find_cdylib(&profile_dir, lib_name)?;
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(target_os = "windows") {
        "win32"
    } else {
        "linux"
    };
    let suffix = node_addon_suffix(os, env::consts::ARCH);
    let dest = out_dir.join(format!("{pkg}.{suffix}"));
    fs::copy(&cdylib, &dest)
        .map_err(|e| format!("failed to copy {} -> {}: {e}", cdylib.display(), dest.display()))?;
    println!("generated Node addon -> {}", dest.display());
    Ok(0)
}

fn run_external_bindgen(
    dir: &Path,
    bin: &str,
    repo_url: &str,
    tag: &str,
    args: &[&str],
) -> Result<(), String> {
    if which_in_path(bin) {
        let status = Command::new(bin)
            .args(args)
            .current_dir(dir)
            .status()
            .map_err(|e| format!("failed to run {bin}: {e}"))?;
        if !status.success() {
            return Err(format!("{bin} failed"));
        }
        return Ok(());
    }
    let manifest = dir.join("uniffi-bindgen/Cargo.toml");
    if manifest.exists() {
        let mut cmd = Command::new("cargo");
        cmd.args([
            "run",
            "--manifest-path",
            "uniffi-bindgen/Cargo.toml",
            "--bin",
            bin,
            "--",
        ])
        .args(args)
        .current_dir(dir);
        let status = cmd
            .status()
            .map_err(|e| format!("failed to run workspace {bin}: {e}"))?;
        if !status.success() {
            return Err(format!("workspace {bin} failed"));
        }
        return Ok(());
    }
    Err(format!(
        "`{bin}` is not on PATH. Install the pinned version with:\n  cargo install --git {repo_url} --tag {tag}"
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
    fn extracts_custom_ubrn_ts_dir_scoped_to_wasm2() {
        assert_eq!(
            extract_ubrn_ts_dir("rust:\n  directory: .\nwasm2:\n  ts: \"app/bindings/generated\" # out\n"),
            PathBuf::from("app/bindings/generated")
        );
        assert_eq!(
            extract_ubrn_ts_dir(
                "bindings:\n  ts: src/rn-generated\nwasm2:\n  features:\n    - client\n  ts: src/wasm-generated\n"
            ),
            PathBuf::from("src/wasm-generated")
        );
        assert_eq!(
            extract_ubrn_ts_dir("bindings:\n  ts: src/rn-generated\nrust:\n  directory: .\n"),
            PathBuf::from("src/generated")
        );
    }

    #[test]
    fn maps_rust_arch_to_node_process_arch_for_all_platforms() {
        assert_eq!(node_addon_suffix("darwin", "aarch64"), "darwin-arm64.node");
        assert_eq!(node_addon_suffix("darwin", "x86_64"), "darwin-x64.node");
        assert_eq!(node_addon_suffix("linux", "x86_64"), "linux-x64-gnu.node");
        assert_eq!(node_addon_suffix("linux", "aarch64"), "linux-arm64-gnu.node");
        assert_eq!(node_addon_suffix("win32", "x86_64"), "win32-x64-msvc.node");
        assert_eq!(node_addon_suffix("win32", "aarch64"), "win32-arm64-msvc.node");
        assert_eq!(node_addon_suffix("win32", "x86"), "win32-ia32-msvc.node");
    }
}
