use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Args;
use pactum_core::ContractCatalog;
use serde::Deserialize;

use crate::check::{discover_pactum_crates, find_crate_dir, is_contract_crate_name};

static NEXT_RUNNER_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Args, Debug, Clone)]
pub(crate) struct IdlArgs {
    /// Contract crate package name (auto-detected if unique in workspace)
    #[arg(long = "crate", short = 'p')]
    pub crate_name: Option<String>,
    /// Workspace or crate directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Comma-separated Cargo features to enable when compiling the contract crate
    #[arg(long = "features", short = 'F', value_delimiter = ',')]
    pub features: Vec<String>,
    /// Output file path (prints to stdout if omitted)
    #[arg(long, short = 'o')]
    pub out: Option<String>,
    /// Pass `--offline` to Cargo when extracting the catalog
    #[arg(long)]
    pub offline: bool,
    /// Disable the persistent IDL runner cache and compile in a fresh temp directory
    #[arg(long = "no-cache")]
    pub no_cache: bool,
}

#[derive(Deserialize)]
struct MetaOut {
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

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn run_idl_args(args: IdlArgs) -> Result<i32, String> {
    let raw = extract_idl_from_crate_opts(
        &args.dir,
        args.crate_name.as_deref(),
        &args.features,
        args.offline,
        None,
        true,
        args.no_cache,
    )?;
    write_idl_output(&raw, args.out.as_deref())?;
    Ok(0)
}

pub(crate) fn write_idl_output(output: &str, out_path: Option<&str>) -> Result<(), String> {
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

fn env_is_truthy(key: &str) -> bool {
    env::var(key).is_ok_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "true" | "1" | "yes"
        )
    })
}

pub(crate) fn strip_windows_verbatim(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{unc}"))
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

fn normalize_cargo_path(path: &Path) -> String {
    strip_windows_verbatim(path)
        .display()
        .to_string()
        .replace('\\', "/")
}

fn resolve_contract_pkg(dir: &Path, crate_override: Option<&str>) -> Result<String, String> {
    if let Some(pkg) = crate_override {
        return Ok(pkg.to_string());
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

fn resolve_pkg_meta(
    dir: &Path,
    pkg: &str,
    offline: bool,
) -> Result<(PathBuf, String, PathBuf, PathBuf), String> {
    let mut cmd = Command::new("cargo");
    cmd.args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(dir);
    if offline {
        cmd.arg("--offline");
    }
    if let Ok(out) = cmd.output() {
        if out.status.success() {
            if let Ok(meta) = serde_json::from_slice::<MetaOut>(&out.stdout) {
                if let Some(p) = meta.packages.into_iter().find(|p| p.name == pkg) {
                    if let Some(target) = p
                        .targets
                        .into_iter()
                        .find(|t| t.kind.iter().any(|k| k == "cdylib" || k == "lib" || k == "rlib"))
                    {
                        let pkg_dir = Path::new(&p.manifest_path)
                            .parent()
                            .map(Path::to_path_buf)
                            .unwrap_or_else(|| dir.to_path_buf());
                        return Ok((
                            pkg_dir,
                            target.name.replace('-', "_"),
                            PathBuf::from(meta.target_directory),
                            PathBuf::from(meta.workspace_root),
                        ));
                    }
                }
            }
        }
    }

    let pkg_dir = find_crate_dir(dir, pkg)
        .ok_or_else(|| format!("contract crate `{pkg}` not found in {}", dir.display()))?;
    let target_dir = dir.join("target");
    Ok((pkg_dir, pkg.replace('-', "_"), target_dir, dir.to_path_buf()))
}

fn runner_cache_key(pkg: &str, canon_pkg_dir: &str, clean_features: &[String]) -> String {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    let mut hash = FNV_OFFSET;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(FNV_PRIME);
    };

    feed(env!("CARGO_PKG_VERSION").as_bytes());
    feed(pkg.as_bytes());
    feed(canon_pkg_dir.as_bytes());

    let mut sorted_feats: Vec<&str> = clean_features.iter().map(String::as_str).collect();
    sorted_feats.sort_unstable();
    sorted_feats.dedup();
    for feat in sorted_feats {
        feed(feat.as_bytes());
    }

    format!("{hash:016x}")
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(existing) = fs::read(path) {
        if existing == bytes {
            return Ok(());
        }
    }
    fs::write(path, bytes).map_err(|e| format!("failed to write {}: {e}", path.display()))
}

pub(crate) fn extract_idl_from_crate(
    dir: &Path,
    crate_override: Option<&str>,
    features: &[String],
    offline_flag: bool,
) -> Result<String, String> {
    extract_idl_from_crate_opts(dir, crate_override, features, offline_flag, None, true, false)
}

pub(crate) fn extract_idl_from_crate_with_target(
    dir: &Path,
    crate_override: Option<&str>,
    features: &[String],
    offline_flag: bool,
    shared_target_dir: Option<&Path>,
) -> Result<String, String> {
    extract_idl_from_crate_opts(
        dir,
        crate_override,
        features,
        offline_flag,
        shared_target_dir,
        false,
        false,
    )
}

pub(crate) fn extract_idl_from_crate_opts(
    dir: &Path,
    crate_override: Option<&str>,
    features: &[String],
    offline_flag: bool,
    shared_target_dir: Option<&Path>,
    cacheable: bool,
    no_cache_flag: bool,
) -> Result<String, String> {
    let offline = offline_flag || env_is_truthy("CARGO_NET_OFFLINE");
    let pkg = resolve_contract_pkg(dir, crate_override)?;
    let (pkg_dir, lib_ident, base_target_dir, workspace_root) =
        resolve_pkg_meta(dir, &pkg, offline)?;
    let canon_pkg_dir = fs::canonicalize(&pkg_dir).unwrap_or(pkg_dir);
    let path_str = normalize_cargo_path(&canon_pkg_dir);

    let clean_features: Vec<String> = features
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();

    let runner_target_dir = shared_target_dir
        .map(Path::to_path_buf)
        .unwrap_or_else(|| base_target_dir.join("pactum-idl-runner"));
    let use_cache = cacheable && !no_cache_flag && !env_is_truthy("PACTUM_IDL_NO_CACHE");

    let (_temp_guard, _lock_guard, runner_dir) = if use_cache {
        let key = runner_cache_key(&pkg, &path_str, &clean_features);
        let runners_root = runner_target_dir.join("runners");
        fs::create_dir_all(&runners_root)
            .map_err(|e| format!("failed to create {}: {e}", runners_root.display()))?;
        let lock_path = runners_root.join(format!("{key}.lock"));
        let lock_file = fs::OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| format!("failed to open {}: {e}", lock_path.display()))?;
        lock_file
            .lock()
            .map_err(|e| format!("failed to lock {}: {e}", lock_path.display()))?;
        let dir = runners_root.join(&key);
        fs::create_dir_all(dir.join("src"))
            .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        (None, Some(lock_file), dir)
    } else {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = NEXT_RUNNER_ID.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!(
            "pactum-idl-{}-{}-{}",
            std::process::id(),
            nanos,
            seq
        ));
        fs::create_dir_all(dir.join("src"))
            .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        (Some(TempDirGuard(dir.clone())), None, dir)
    };

    let mut dep_tbl = toml_edit::InlineTable::new();
    dep_tbl.insert("path", toml_edit::Value::from(path_str.as_str()));
    if !clean_features.is_empty() {
        let mut feat_arr = toml_edit::Array::new();
        for f in &clean_features {
            feat_arr.push(f.as_str());
        }
        dep_tbl.insert("features", toml_edit::Value::Array(feat_arr));
    }

    let mut doc = toml_edit::DocumentMut::new();
    doc["workspace"] = toml_edit::Item::Table(toml_edit::Table::new());
    let mut pkg_tbl = toml_edit::Table::new();
    pkg_tbl["name"] = toml_edit::value("pactum-idl-runner");
    pkg_tbl["version"] = toml_edit::value("0.0.0");
    pkg_tbl["edition"] = toml_edit::value("2021");
    doc["package"] = toml_edit::Item::Table(pkg_tbl);
    let mut deps_tbl = toml_edit::Table::new();
    deps_tbl[pkg.as_str()] = toml_edit::value(dep_tbl);
    doc["dependencies"] = toml_edit::Item::Table(deps_tbl);

    write_if_changed(&runner_dir.join("Cargo.toml"), doc.to_string().as_bytes())?;

    let ws_lock = workspace_root.join("Cargo.lock");
    let local_lock = dir.join("Cargo.lock");
    if ws_lock.exists() {
        if let Ok(lock_bytes) = fs::read(&ws_lock) {
            let _ = write_if_changed(&runner_dir.join("Cargo.lock"), &lock_bytes);
        }
    } else if local_lock.exists() {
        if let Ok(lock_bytes) = fs::read(&local_lock) {
            let _ = write_if_changed(&runner_dir.join("Cargo.lock"), &lock_bytes);
        }
    }

    let main_rs = format!(
        "fn main() {{\n\
             let json = {lib_ident}::contract_idl_json().expect(\"contract_idl_json failed\");\n\
             print!(\"{{json}}\");\n\
         }}\n"
    );
    write_if_changed(&runner_dir.join("src/main.rs"), main_rs.as_bytes())?;

    let mut cmd = Command::new("cargo");
    cmd.args(["run", "--quiet", "--manifest-path"])
        .arg(runner_dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &runner_target_dir);
    if offline {
        cmd.arg("--offline");
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to execute IDL runner for `{pkg}`: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "failed to extract IDL from `{pkg}`:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    let raw = String::from_utf8(out.stdout)
        .map_err(|e| format!("IDL output for `{pkg}` was not valid UTF-8: {e}"))?;
    let _: ContractCatalog = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid ContractCatalog JSON emitted by `{pkg}`: {e}"))?;
    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_live_idl_from_todos_contract_offline_and_from_member_subdir() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let raw = extract_idl_from_crate(repo_root, Some("todos-contract"), &[], true).unwrap();
        let catalog: ContractCatalog = serde_json::from_str(&raw).unwrap();
        assert_eq!(catalog.name, "todos");
        assert!(!catalog.operations.is_empty());
        assert!(!catalog.models.is_empty());

        let subdir = repo_root.join("examples/todos/contract");
        let raw_sub = extract_idl_from_crate(&subdir, Some("todos-contract"), &[], true).unwrap();
        let catalog_sub: ContractCatalog = serde_json::from_str(&raw_sub).unwrap();
        assert_eq!(catalog_sub.name, "todos");
    }

    #[test]
    fn runner_cache_key_is_deterministic_and_sensitive_to_inputs() {
        let k1 = runner_cache_key("todos-contract", "/repo/todos", &["server".into(), "client".into()]);
        let k2 = runner_cache_key("todos-contract", "/repo/todos", &["client".into(), "server".into(), "server".into()]);
        let k3 = runner_cache_key("todos-contract", "/repo/todos", &["server".into()]);
        let k4 = runner_cache_key("other-contract", "/repo/todos", &["server".into(), "client".into()]);
        let k5 = runner_cache_key("todos-contract", "/repo/other", &["server".into(), "client".into()]);
        assert_eq!(k1.len(), 16);
        assert_eq!(k1, k2);
        assert_ne!(k1, k3);
        assert_ne!(k1, k4);
        assert_ne!(k1, k5);
    }

    #[test]
    fn write_if_changed_preserves_mtime_when_content_matches() {
        let dir = env::temp_dir().join(format!("pactum-wic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sample.txt");

        write_if_changed(&file, b"hello").unwrap();
        let m1 = fs::metadata(&file).unwrap().modified().unwrap();

        std::thread::sleep(std::time::Duration::from_millis(20));
        write_if_changed(&file, b"hello").unwrap();
        let m2 = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(m1, m2, "unchanged content should not rewrite file");

        std::thread::sleep(std::time::Duration::from_millis(20));
        write_if_changed(&file, b"world").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"world");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cached_idl_runner_reuses_files_across_repeated_runs() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let (pkg_dir, _, base_target_dir, _) =
            resolve_pkg_meta(repo_root, "todos-contract", true).unwrap();
        let canon_pkg_dir = fs::canonicalize(&pkg_dir).unwrap_or(pkg_dir);
        let path_str = normalize_cargo_path(&canon_pkg_dir);
        let key = runner_cache_key("todos-contract", &path_str, &[]);
        let cached_dir = base_target_dir
            .join("pactum-idl-runner")
            .join("runners")
            .join(&key);

        let first = extract_idl_from_crate(repo_root, Some("todos-contract"), &[], true).unwrap();
        assert!(cached_dir.join("Cargo.toml").is_file());
        assert!(cached_dir.join("src/main.rs").is_file());
        let toml_m1 = fs::metadata(cached_dir.join("Cargo.toml"))
            .unwrap()
            .modified()
            .unwrap();
        let main_m1 = fs::metadata(cached_dir.join("src/main.rs"))
            .unwrap()
            .modified()
            .unwrap();

        std::thread::sleep(std::time::Duration::from_millis(20));
        let second = extract_idl_from_crate(repo_root, Some("todos-contract"), &[], true).unwrap();
        assert_eq!(first, second);
        let toml_m2 = fs::metadata(cached_dir.join("Cargo.toml"))
            .unwrap()
            .modified()
            .unwrap();
        let main_m2 = fs::metadata(cached_dir.join("src/main.rs"))
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(toml_m1, toml_m2);
        assert_eq!(main_m1, main_m2);
    }

    #[test]
    fn normalizes_windows_unc_paths_cleanly() {
        assert_eq!(
            strip_windows_verbatim(Path::new(r"\\?\C:\Users\dev\contract")),
            PathBuf::from(r"C:\Users\dev\contract")
        );
        assert_eq!(
            strip_windows_verbatim(Path::new(r"\\?\UNC\server\share\contract")),
            PathBuf::from(r"\\server\share\contract")
        );
        assert_eq!(
            strip_windows_verbatim(Path::new("/tmp/contract")),
            PathBuf::from("/tmp/contract")
        );
        assert_eq!(
            normalize_cargo_path(Path::new(r"\\?\C:\Users\dev\contract")),
            "C:/Users/dev/contract"
        );
        assert_eq!(
            normalize_cargo_path(Path::new(r"\\?\UNC\server\share\contract")),
            "//server/share/contract"
        );
    }
}
