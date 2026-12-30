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

use clap::Args;

#[derive(Args, Debug, Clone)]
pub(crate) struct SkillArgs {
    /// Target directory (defaults to current directory)
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Install globally under `$HOME/.agents/skills/pactum/`
    #[arg(long)]
    pub global: bool,
    /// Also write `.claude/skills/pactum` symlink
    #[arg(long)]
    pub claude: bool,
}

pub(crate) fn run_skill_args(args: SkillArgs) -> Result<i32, String> {
    let installed = install_skill(&args.dir, args.global, args.claude)?;
    println!("installed pactum agent skill -> {}", installed.display());
    Ok(0)
}

pub(crate) fn install_skill(dir: &Path, global: bool, claude: bool) -> Result<PathBuf, String> {
    let root = if global {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .ok_or("cannot determine home directory for --global")?;
        PathBuf::from(home)
    } else {
        dir.to_path_buf()
    };

    let skill_dir = root.join(".agents/skills/pactum");
    fs::create_dir_all(skill_dir.join("references"))
        .map_err(|e| format!("failed to create {}: {e}", skill_dir.display()))?;

    for (rel, contents) in SKILL_FILES {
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

    #[test]
    fn embedded_skill_matches_canonical_skill_byte_for_byte() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let canonical_root = manifest_dir
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(".agents/skills/pactum");
        let embedded_root = manifest_dir.join("embedded-skill");

        for (rel, embedded) in SKILL_FILES {
            let disk = fs::read_to_string(canonical_root.join(rel))
                .unwrap_or_else(|e| panic!("missing canonical skill file {rel}: {e}"));
            assert_eq!(
                &disk, embedded,
                "embedded-skill/{rel} is out of sync with .agents/skills/pactum/{rel}"
            );
        }

        let mut canonical_files = Vec::new();
        collect_md_files(&canonical_root, &canonical_root, &mut canonical_files);
        canonical_files.sort();

        let mut embedded_files = Vec::new();
        collect_md_files(&embedded_root, &embedded_root, &mut embedded_files);
        embedded_files.sort();

        assert_eq!(
            canonical_files, embedded_files,
            "file set mismatch between .agents/skills/pactum and crates/cargo-pactum/embedded-skill"
        );

        for rel in canonical_files {
            assert!(
                SKILL_FILES.iter().any(|(embedded_rel, _)| *embedded_rel == rel),
                ".agents/skills/pactum/{rel} is missing from SKILL_FILES in skill.rs"
            );
        }
    }
}
