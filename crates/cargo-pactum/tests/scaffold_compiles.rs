use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_cli(dir: &Path, args: &[&str]) {
    let bin = env!("CARGO_BIN_EXE_cargo-pactum");
    let out = Command::new(bin)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to execute cargo-pactum binary");
    assert!(
        out.status.success(),
        "cargo-pactum {:?} failed:\nstdout:\n{}\nstderr:\n{}",
        args,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
}

fn patch_pactum_dep(manifest_path: &Path, repo_pactum: &Path) {
    let raw = fs::read_to_string(manifest_path).expect("read scaffold Cargo.toml");
    let expected_prefix = concat!(
        "pactum = \"",
        env!("CARGO_PKG_VERSION_MAJOR"),
        ".",
        env!("CARGO_PKG_VERSION_MINOR"),
        "\""
    );
    assert!(
        raw.contains(expected_prefix),
        "expected `{expected_prefix}` in {}:\n{raw}",
        manifest_path.display()
    );
    let norm_path = repo_pactum.display().to_string().replace('\\', "/");
    let patched = raw.replace(
        expected_prefix,
        &format!("pactum = {{ path = \"{norm_path}\" }}"),
    );
    fs::write(manifest_path, patched).expect("write patched Cargo.toml");
}

#[test]
fn scaffolded_workspace_with_added_items_compiles_and_passes_check() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root");
    let repo_pactum = repo_root.join("crates/pactum");

    let temp_root = env::temp_dir().join(format!(
        "pactum-scaffold-compiles-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp dir");
    let _guard = TempDirGuard(temp_root.clone());

    let dir_arg = temp_root.to_str().expect("utf8 temp path");
    run_cli(
        repo_root,
        &["init", "shop", "--dir", dir_arg, "--with-logic", "--no-skill"],
    );
    run_cli(
        repo_root,
        &["add", "rule", "sku", "--type", "String", "--dir", dir_arg],
    );
    run_cli(
        repo_root,
        &[
            "add",
            "model",
            "ItemView",
            "--fields",
            "id:String,title:String",
            "--dir",
            dir_arg,
        ],
    );
    run_cli(
        repo_root,
        &[
            "add",
            "operation",
            "create_item",
            "--method",
            "POST",
            "--path",
            "/api/items",
            "--body",
            "CreateItemBody",
            "--response",
            "ItemView",
            "--status",
            "201",
            "--dir",
            dir_arg,
        ],
    );
    run_cli(
        repo_root,
        &[
            "add",
            "command",
            "ReserveStock",
            "--reply",
            "ReserveAck",
            "--enum",
            "ShopCommand",
            "--fields",
            "sku:String,qty:u32",
            "--dir",
            dir_arg,
        ],
    );
    run_cli(repo_root, &["add", "logic", "check_qty", "--dir", dir_arg]);

    patch_pactum_dep(&temp_root.join("contract/Cargo.toml"), &repo_pactum);
    patch_pactum_dep(&temp_root.join("logic/Cargo.toml"), &repo_pactum);
    fs::copy(repo_root.join("Cargo.lock"), temp_root.join("Cargo.lock"))
        .expect("copy Cargo.lock into temp workspace");

    let target_dir = temp_root.join("target");
    let cargo_out = Command::new("cargo")
        .args(["test", "--workspace", "--offline"])
        .current_dir(&temp_root)
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()
        .expect("run cargo test on scaffolded workspace");
    assert!(
        cargo_out.status.success(),
        "scaffolded workspace `cargo test --workspace --offline` failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&cargo_out.stdout),
        String::from_utf8_lossy(&cargo_out.stderr),
    );

    let boltffi_out = Command::new("cargo")
        .args(["test", "-p", "shop-contract", "--features", "boltffi", "--offline"])
        .current_dir(&temp_root)
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()
        .expect("run cargo test --features boltffi on scaffolded contract");
    assert!(
        boltffi_out.status.success(),
        "scaffolded contract `cargo test -p shop-contract --features boltffi --offline` failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&boltffi_out.stdout),
        String::from_utf8_lossy(&boltffi_out.stderr),
    );

    run_cli(repo_root, &["check", "--dir", dir_arg]);
}
