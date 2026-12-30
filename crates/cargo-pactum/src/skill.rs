use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const SKILL_FILES: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../embedded-skill/SKILL.md")),
    (
        "references/setup-and-adoption.md",
        include_str!("../embedded-skill/references/setup-and-adoption.md"),
    ),
    (
        "references/migrating-to-boltffi.md",
        include_str!("../embedded-skill/references/migrating-to-boltffi.md"),
    ),
    (
        "references/existing-rust-cores.md",
        include_str!("../embedded-skill/references/existing-rust-cores.md"),
    ),
    (
        "references/adding-items.md",
        include_str!("../embedded-skill/references/adding-items.md"),
    ),
    (
        "references/versions.md",
        include_str!("../embedded-skill/references/versions.md"),
    ),
    (
        "references/annotations-model.md",
        include_str!("../embedded-skill/references/annotations-model.md"),
    ),
    (
        "references/business-logic.md",
        include_str!("../embedded-skill/references/business-logic.md"),
    ),
    (
        "references/types-and-codec.md",
        include_str!("../embedded-skill/references/types-and-codec.md"),
    ),
    (
        "references/hosts.md",
        include_str!("../embedded-skill/references/hosts.md"),
    ),
    (
        "references/client-boltffi.md",
        include_str!("../embedded-skill/references/client-boltffi.md"),
    ),
];

pub const MIGRATE_SKILL_FILES: &[(&str, &str)] = &[(
    "SKILL.md",
    include_str!("../embedded-migrate-skill/SKILL.md"),
)];

use clap::Args;

#[derive(Args, Debug, Clone)]
pub(crate) struct SkillArgs {
    /// Target directory (defaults to current directory)
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Install globally under `$HOME/.agents/skills/`
    #[arg(long)]
    pub global: bool,
    /// Also write `.claude/skills` symlink
    #[arg(long)]
    pub claude: bool,
    /// Install the BoltFFI migration skill (`pactum-migrate-boltffi`)
    #[arg(long)]
    pub migration: bool,
    /// Install both `pactum` and `pactum-migrate-boltffi` skills
    #[arg(long)]
    pub all: bool,
}

pub(crate) fn run_skill_args(args: SkillArgs) -> Result<i32, String> {
    if args.all {
        let main_dir = install_skill(&args.dir, args.global, args.claude)?;
        println!("installed pactum agent skill -> {}", main_dir.display());
        let migrate_dir = install_migration_skill(&args.dir, args.global, args.claude)?;
        println!(
            "installed pactum-migrate-boltffi agent skill -> {}",
            migrate_dir.display()
        );
    } else if args.migration {
        let migrate_dir = install_migration_skill(&args.dir, args.global, args.claude)?;
        println!(
            "installed pactum-migrate-boltffi agent skill -> {}",
            migrate_dir.display()
        );
    } else {
        let installed = install_skill(&args.dir, args.global, args.claude)?;
        println!("installed pactum agent skill -> {}", installed.display());
    }
    Ok(0)
}

pub(crate) fn install_skill(dir: &Path, global: bool, claude: bool) -> Result<PathBuf, String> {
    install_named_skill(dir, global, claude, "pactum", SKILL_FILES)
}

pub(crate) fn install_migration_skill(
    dir: &Path,
    global: bool,
    claude: bool,
) -> Result<PathBuf, String> {
    install_named_skill(
        dir,
        global,
        claude,
        "pactum-migrate-boltffi",
        MIGRATE_SKILL_FILES,
    )
}

fn install_named_skill(
    dir: &Path,
    global: bool,
    claude: bool,
    skill_name: &str,
    files: &[(&str, &str)],
) -> Result<PathBuf, String> {
    let root = if global {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .ok_or("cannot determine home directory for --global")?;
        PathBuf::from(home)
    } else {
        dir.to_path_buf()
    };

    let skill_dir = root.join(".agents/skills").join(skill_name);
    fs::create_dir_all(&skill_dir)
        .map_err(|e| format!("failed to create {}: {e}", skill_dir.display()))?;

    for (rel, contents) in files {
        let target = skill_dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        fs::write(&target, contents)
            .map_err(|e| format!("failed to write {}: {e}", target.display()))?;
    }

    if !global && (claude || root.join(".claude").exists()) {
        ensure_claude_symlink(&root)?;
    }

    Ok(skill_dir)
}

fn ensure_claude_symlink(root: &Path) -> Result<(), String> {
    let claude_dir = root.join(".claude");
    fs::create_dir_all(&claude_dir)
        .map_err(|e| format!("failed to create {}: {e}", claude_dir.display()))?;
    let link_path = claude_dir.join("skills");
    if link_path.exists() || fs::symlink_metadata(&link_path).is_ok() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../.agents/skills", &link_path)
            .map_err(|e| format!("failed to symlink {}: {e}", link_path.display()))?;
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir("..\\.agents\\skills", &link_path)
            .map_err(|e| format!("failed to symlink {}: {e}", link_path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect_md_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                collect_md_files(root, &path, out);
            } else if path.extension().is_some_and(|e| e == "md") {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push(rel);
            }
        }
    }

    fn assert_skill_synced(
        canonical_root: &Path,
        embedded_root: &Path,
        embedded_files_table: &[(&str, &str)],
        label: &str,
    ) {
        for (rel, embedded) in embedded_files_table {
            let disk = fs::read_to_string(canonical_root.join(rel))
                .unwrap_or_else(|e| panic!("missing canonical {label} file {rel}: {e}"));
            assert_eq!(
                &disk, embedded,
                "{label} embedded/{rel} is out of sync with canonical/{rel}"
            );
        }

        let mut canonical_files = Vec::new();
        collect_md_files(canonical_root, canonical_root, &mut canonical_files);
        canonical_files.sort();

        let mut embedded_files = Vec::new();
        collect_md_files(embedded_root, embedded_root, &mut embedded_files);
        embedded_files.sort();

        assert_eq!(
            canonical_files, embedded_files,
            "file set mismatch between canonical and embedded {label}"
        );

        for rel in canonical_files {
            assert!(
                embedded_files_table
                    .iter()
                    .any(|(embedded_rel, _)| *embedded_rel == rel),
                "canonical {label}/{rel} is missing from embedded table in skill.rs"
            );
        }
    }

    #[test]
    fn embedded_skill_matches_canonical_skill_byte_for_byte() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().unwrap().parent().unwrap();

        assert_skill_synced(
            &repo_root.join(".agents/skills/pactum"),
            &manifest_dir.join("embedded-skill"),
            SKILL_FILES,
            "pactum",
        );
        assert_skill_synced(
            &repo_root.join(".agents/skills/pactum-migrate-boltffi"),
            &manifest_dir.join("embedded-migrate-skill"),
            MIGRATE_SKILL_FILES,
            "pactum-migrate-boltffi",
        );
    }

    #[test]
    fn installs_migration_and_all_skills_offline() {
        let tmp = env::temp_dir().join(format!("pactum-skill-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);

        let mig_dir = tmp.join("mig");
        let code = run_skill_args(SkillArgs {
            dir: mig_dir.clone(),
            global: false,
            claude: false,
            migration: true,
            all: false,
        })
        .unwrap();
        assert_eq!(code, 0);
        assert!(mig_dir.join(".agents/skills/pactum-migrate-boltffi/SKILL.md").is_file());
        assert!(!mig_dir.join(".agents/skills/pactum/SKILL.md").exists());

        let all_dir = tmp.join("all");
        let code = run_skill_args(SkillArgs {
            dir: all_dir.clone(),
            global: false,
            claude: false,
            migration: false,
            all: true,
        })
        .unwrap();
        assert_eq!(code, 0);
        assert!(all_dir.join(".agents/skills/pactum/SKILL.md").is_file());
        assert!(all_dir.join(".agents/skills/pactum/references/migrating-to-boltffi.md").is_file());
        assert!(all_dir.join(".agents/skills/pactum-migrate-boltffi/SKILL.md").is_file());

        let _ = fs::remove_dir_all(&tmp);
    }
}
