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
        "references/client-uniffi.md",
        include_str!("../embedded-skill/references/client-uniffi.md"),
    ),
];

pub fn run_skill(args: &[String]) -> Result<i32, String> {
    let mut dir = PathBuf::from(".");
    let mut global = false;
    let mut claude = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                i += 1;
                let val = args.get(i).ok_or("--dir requires a directory path")?;
                dir = PathBuf::from(val);
            }
            "--global" => global = true,
            "--claude" => claude = true,
            "-h" | "--help" => {
                println!(
                    "Usage: cargo pactum skill [--dir <path>] [--global] [--claude]\n\
                     \n\
                     Installs the embedded `pactum` agent skill into `.agents/skills/pactum/`\n\
                     (or `$HOME/.agents/skills/pactum/` with `--global`)."
                );
                return Ok(0);
            }
            other => return Err(format!("unknown flag `{other}`")),
        }
        i += 1;
    }

    let installed = install_skill(&dir, global, claude)?;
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

    #[test]
    fn embedded_skill_matches_canonical_skill_byte_for_byte() {
        let canonical_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(".agents/skills/pactum");
        for (rel, embedded) in SKILL_FILES {
            let disk = fs::read_to_string(canonical_root.join(rel))
                .unwrap_or_else(|e| panic!("missing canonical skill file {rel}: {e}"));
            assert_eq!(
                &disk, embedded,
                "embedded-skill/{rel} is out of sync with .agents/skills/pactum/{rel}"
            );
        }

        let mut on_disk = vec!["SKILL.md".to_string()];
        let refs_dir = canonical_root.join("references");
        for entry in fs::read_dir(&refs_dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "md") {
                let name = path.file_name().unwrap().to_str().unwrap();
                on_disk.push(format!("references/{name}"));
            }
        }
        for rel in on_disk {
            assert!(
                SKILL_FILES.iter().any(|(embedded_rel, _)| *embedded_rel == rel),
                ".agents/skills/pactum/{rel} is missing from SKILL_FILES in skill.rs"
            );
        }
    }
}
