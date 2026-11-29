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

pub fn run_bindgen(args: &[String]) -> Result<i32, String> {
    let mut lang: Option<String> = None;
    let mut crate_name: Option<String> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut config_path: Option<PathBuf> = None;
    let mut dir = PathBuf::from(".");
    let mut release = false;
    let mut copy_lib = true;
    let mut extra_features: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" => {
                i += 1;
                lang = Some(
                    args.get(i)
                        .ok_or("--lang requires python|kotlin|swift|wasm|node|go|cs")?
                        .to_ascii_lowercase(),
                );
            }
            "--crate" | "-p" => {
                i += 1;
                crate_name = Some(args.get(i).ok_or("--crate requires a package name")?.clone());
            }
            "--out" => {
                i += 1;
                out_dir = Some(PathBuf::from(args.get(i).ok_or("--out requires a directory")?));
            }
            "--config" => {
                i += 1;
                config_path = Some(PathBuf::from(args.get(i).ok_or("--config requires a path")?));
            }
            "--dir" => {
                i += 1;
                dir = PathBuf::from(args.get(i).ok_or("--dir requires a directory path")?);
            }
            "--features" | "-F" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("--features requires a comma-separated list of Cargo features")?;
                for feat in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    if !extra_features.iter().any(|f| f == feat) {
                        extra_features.push(feat.to_string());
                    }
                }
            }
            "--release" => release = true,
            "--no-copy-lib" => copy_lib = false,
            "-h" | "--help" => {
                print_bindgen_help();
                return Ok(0);
            }
            other => return Err(format!("unknown flag `{other}`")),
        }
        i += 1;
    }

    let lang = lang.ok_or("usage: cargo pactum bindgen --lang <python|kotlin|swift|wasm|node|go|cs> [options]")?;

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
    let out = out_dir.unwrap_or_else(|| dir.join("generated").join(&lang));
    fs::create_dir_all(&out).map_err(|e| format!("failed to create {}: {e}", out.display()))?;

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
                let dest = out.join(cdylib.file_name().ok_or("missing cdylib file name")?);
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
            run_external_bindgen(
                &dir,
                "uniffi-bindgen-cs",
                "https://github.com/NordSecurity/uniffi-bindgen-cs",
                "v0.11.1+v0.31.0",
                &[
                    "--library",
                    "--crate",
                    &lib_name,
                    "--no-format",
                    "--out-dir",
                    out.to_str().ok_or("non-UTF-8 output path")?,
                    cdylib.to_str().ok_or("non-UTF-8 cdylib path")?,
                ],
            )?;
            if copy_lib {
                let dest = out.join(cdylib.file_name().ok_or("missing cdylib file name")?);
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

fn print_bindgen_help() {
    println!(
        "Usage: cargo pactum bindgen --lang <lang> [options]\n\
         \n\
         Languages:\n\
         \tpython | kotlin | swift   Built-in UniFFI 0.31.2 bindgen (zero extra installs)\n\
         \twasm                      Browser WASM2 via `npx ubrn build wasm2`\n\
         \tnode                      Node.js NAPI-RS addon (`.node`)\n\
         \tgo | cs                   Uses `uniffi-bindgen-go` / `uniffi-bindgen-cs` on PATH (or workspace `uniffi-bindgen`)\n\
         \n\
         Options:\n\
         \t--crate, -p <pkg>         Contract or NAPI crate name (auto-detected if unique)\n\
         \t--out <dir>               Output directory (default: generated/<lang>)\n\
         \t--features, -F <csv>      Extra Cargo features (e.g. `server`, `client`)\n\
         \t--config <file>           `ubrn.config.yaml` path for `--lang wasm`\n\
         \t--release                 Build with release / wasm profile\n\
         \t--no-copy-lib             Skip copying `.dylib`/`.so` into Python/C# output dir"
    );
}

fn resolve_default_contract(dir: &Path, lang: &str) -> Result<String, String> {
    if lang == "node" || lang == "napi" {
        let manifest = fs::read_to_string(dir.join("Cargo.toml"))
            .map_err(|e| format!("failed to read Cargo.toml: {e}"))?;
        for m in crate::check::extract_workspace_members(&manifest) {
            if let Ok(c) = fs::read_to_string(dir.join(&m).join("Cargo.toml")) {
                if let Some(name) = crate::check::extract_package_name(&c) {
                    if name.ends_with("-node") {
                        return Ok(name);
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
        let gen_dir = dir.join("src/generated");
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
                            path.to_str().unwrap(),
                            "-o",
                            opt.to_str().unwrap(),
                        ])
                        .status();
                    if st.is_ok_and(|s| s.success()) {
                        let _ = fs::rename(&opt, &path);
                    }
                }
            }
        }
    }
    println!("generated wasm2 bindings");
    Ok(0)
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
    let arch = env::consts::ARCH;
    let suffix = if os == "linux" {
        format!("{os}-{arch}-gnu.node")
    } else if os == "win32" {
        format!("{os}-{arch}-msvc.node")
    } else {
        let darwin_arch = if arch == "aarch64" { "arm64" } else { arch };
        format!("{os}-{darwin_arch}.node")
    };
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
    if dir.join("uniffi-bindgen/Cargo.toml").exists() {
        let mut cmd = Command::new("cargo");
        cmd.args(["run", "-p", "uniffi-bindgen", "--bin", bin, "--"])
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

fn which_in_path(bin: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&paths).any(|p| p.join(bin).is_file())
}
