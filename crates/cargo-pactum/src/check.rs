use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BANNED_IO_CRATES: &[&str] = &[
    "tokio",
    "axum",
    "hyper",
    "reqwest",
    "rusqlite",
    "sqlx",
    "mio",
    "tonic",
    "actix-web",
    "warp",
];

const BANNED_CODE_TOKENS: &[&str] = &["Controller", "dispatch", "ws_channel"];

const ALLOWED_FRONTMATTER_KEYS: &[&str] = &[
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
];

pub fn run_check(args: &[String]) -> Result<i32, String> {
    let mut root = PathBuf::from(".");
    let mut skill_dir: Option<PathBuf> = None;
    let mut crates: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                i += 1;
                let val = args.get(i).ok_or("--dir requires a directory path")?;
                root = PathBuf::from(val);
            }
            "--skill" => {
                i += 1;
                let val = args.get(i).ok_or("--skill requires a directory path")?;
                skill_dir = Some(PathBuf::from(val));
            }
            "-p" | "--package" => {
                i += 1;
                let val = args.get(i).ok_or("-p requires a crate name")?;
                crates.push(val.clone());
            }
            "-h" | "--help" => {
                println!(
                    "Usage: cargo pactum check [--dir <path>] [--skill <dir>] [-p <crate>]"
                );
                return Ok(0);
            }
            other => return Err(format!("unknown flag `{other}`")),
        }
        i += 1;
    }

    let skill_dir = skill_dir.unwrap_or_else(|| root.join(".agents/skills/pactum"));

    if crates.is_empty() {
        crates = discover_pactum_crates(&root)?;
    }
    if crates.is_empty() {
        return Err("no contract (`*-contract` / `contract`) or logic (`*-logic` / `logic`) crates found".to_string());
    }

    for pkg in &crates {
        let dir = find_crate_dir(&root, pkg);
        let out = Command::new("cargo")
            .args(["tree", "-p", pkg, "-e", "normal"])
            .current_dir(&root)
            .output()
            .map_err(|e| format!("failed to run cargo tree for {pkg}: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "cargo tree -p {pkg} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let tree = String::from_utf8_lossy(&out.stdout);
        for banned in BANNED_IO_CRATES {
            if tree
                .lines()
                .any(|line| line.contains(&format!(" {banned} v")) || line.starts_with(&format!("{banned} v")))
            {
                return Err(format!("pactum crate `{pkg}` pulls banned IO crate `{banned}`"));
            }
        }
        if let Some(crate_dir) = dir {
            scan_dir_for_banned_tokens(&crate_dir.join("src"), pkg)?;
        }
        if is_logic_crate_name(pkg) {
            println!("ok logic crate: {pkg}");
        } else {
            println!("ok contract crate: {pkg}");
        }
    }

    if skill_dir.exists() {
        validate_skill_dir(&skill_dir)?;
        println!("ok skill spec: {}", skill_dir.display());
    }

    Ok(0)
}

pub(crate) fn is_contract_crate_name(name: &str) -> bool {
    name == "contract" || name.ends_with("-contract")
}

pub(crate) fn is_logic_crate_name(name: &str) -> bool {
    name == "logic" || name.ends_with("-logic")
}

pub(crate) fn discover_pactum_crates(root: &Path) -> Result<Vec<String>, String> {
    let manifest_path = root.join("Cargo.toml");
    let cargo_toml = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("failed to read {}: {e}", manifest_path.display()))?;
    let mut out = Vec::new();

    if let Some(pkg_name) = extract_package_name(&cargo_toml) {
        if is_contract_crate_name(&pkg_name) || is_logic_crate_name(&pkg_name) {
            out.push(pkg_name);
        }
    }

    for member in extract_workspace_members(&cargo_toml) {
        let member_toml = root.join(&member).join("Cargo.toml");
        if let Ok(content) = fs::read_to_string(member_toml) {
            if let Some(name) = extract_package_name(&content) {
                if (is_contract_crate_name(&name) || is_logic_crate_name(&name))
                    && !out.contains(&name)
                {
                    out.push(name);
                }
            }
        }
    }
    Ok(out)
}

pub(crate) fn find_crate_dir(root: &Path, pkg: &str) -> Option<PathBuf> {
    let cargo_toml = fs::read_to_string(root.join("Cargo.toml")).ok()?;
    if extract_package_name(&cargo_toml).as_deref() == Some(pkg) {
        return Some(root.to_path_buf());
    }
    for member in extract_workspace_members(&cargo_toml) {
        let dir = root.join(&member);
        if let Ok(content) = fs::read_to_string(dir.join("Cargo.toml")) {
            if extract_package_name(&content).as_deref() == Some(pkg) {
                return Some(dir);
            }
        }
    }
    None
}

pub(crate) fn extract_workspace_members(cargo_toml: &str) -> Vec<String> {
    let mut in_workspace = false;
    let mut in_members = false;
    let mut out = Vec::new();
    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && !in_members {
            in_workspace = trimmed == "[workspace]";
            continue;
        }
        if !in_workspace {
            continue;
        }
        if !in_members {
            if let Some(rest) = trimmed.strip_prefix("members") {
                if let Some(after_eq) = rest.trim().strip_prefix('=') {
                    in_members = true;
                    collect_quoted_strings(after_eq, &mut out);
                    if after_eq.contains(']') {
                        in_members = false;
                    }
                }
            }
        } else {
            collect_quoted_strings(trimmed, &mut out);
            if trimmed.contains(']') {
                in_members = false;
            }
        }
    }
    out
}

fn collect_quoted_strings(s: &str, out: &mut Vec<String>) {
    let mut rest = s;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        let item = after[..end].trim();
        if !item.is_empty() {
            out.push(item.to_string());
        }
        rest = &after[end + 1..];
    }
}

pub(crate) fn extract_package_name(cargo_toml: &str) -> Option<String> {
    let mut in_pkg = false;
    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_pkg = trimmed == "[package]";
            continue;
        }
        if in_pkg {
            if let Some(rest) = trimmed.strip_prefix("name") {
                let rest = rest.trim();
                if let Some(val) = rest.strip_prefix('=') {
                    return Some(val.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    None
}

fn scan_dir_for_banned_tokens(dir: &Path, pkg: &str) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir_for_banned_tokens(&path, pkg)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            for (idx, line) in text.lines().enumerate() {
                let code_part = line.split("//").next().unwrap_or("");
                for token in BANNED_CODE_TOKENS {
                    if code_part.contains(token) {
                        return Err(format!(
                            "contract crate `{pkg}` contains banned handler/router token `{token}` at {}:{}",
                            path.display(),
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_skill_dir(skill_dir: &Path) -> Result<(), String> {
    let skill_md = skill_dir.join("SKILL.md");
    let content = fs::read_to_string(&skill_md)
        .map_err(|e| format!("failed to read {}: {e}", skill_md.display()))?;
    let lines: Vec<&str> = content.lines().collect();
    if lines.len() >= 500 {
        return Err(format!(
            "SKILL.md has {} lines; must stay under 500",
            lines.len()
        ));
    }
    if lines.first().copied() != Some("---") {
        return Err("SKILL.md missing starting YAML frontmatter `---`".to_string());
    }
    let Some(end_idx) = lines.iter().skip(1).position(|l| *l == "---").map(|i| i + 1) else {
        return Err("SKILL.md missing closing YAML frontmatter `---`".to_string());
    };

    let mut skill_name: Option<String> = None;
    for fm_line in &lines[1..end_idx] {
        if fm_line.trim().is_empty() || fm_line.starts_with(' ') || fm_line.starts_with('\t') {
            continue;
        }
        let Some((key, val)) = fm_line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if !ALLOWED_FRONTMATTER_KEYS.contains(&key) {
            return Err(format!(
                "SKILL.md frontmatter key `{key}` is not one of the 6 allowed Agent Skills spec keys"
            ));
        }
        if key == "name" {
            skill_name = Some(val.trim().trim_matches('"').to_string());
        }
    }

    let expected_name = skill_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("invalid skill directory name")?;
    if skill_name.as_deref() != Some(expected_name) {
        return Err(format!(
            "SKILL.md `name` ({skill_name:?}) must match directory `{expected_name}`"
        ));
    }

    for (line_no, line) in lines.iter().enumerate() {
        let mut rest = *line;
        while let Some(pos) = rest.find("](") {
            let after = &rest[pos + 2..];
            let Some(end) = after.find(')') else { break };
            let target = after[..end].trim();
            rest = &after[end + 1..];
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with('#')
                || target.starts_with("file://")
            {
                continue;
            }
            let clean = target.split('#').next().unwrap_or(target);
            if clean.is_empty() {
                continue;
            }
            let slash_count = clean.matches('/').count();
            if slash_count > 1 || clean.starts_with("..") {
                return Err(format!(
                    "SKILL.md:{} link `{clean}` must be at most one level deep",
                    line_no + 1
                ));
            }
            if !skill_dir.join(clean).exists() {
                return Err(format!(
                    "SKILL.md:{} references missing file `{clean}`",
                    line_no + 1
                ));
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn validates_workspace_skill_spec() {
        let skill_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(".agents/skills/pactum");
        validate_skill_dir(&skill_dir).unwrap();
    }

    #[test]
    fn discovers_workspace_and_single_crate_packages() {
        let dir = env::temp_dir().join(format!("pactum-cli-discover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a-contract")).unwrap();
        fs::create_dir_all(dir.join("b-logic")).unwrap();
        fs::create_dir_all(dir.join("c-host")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nmembers = [\n    \"a-contract\",\n    \"b-logic\",\n    \"c-host\",\n]\n",
        )
        .unwrap();
        fs::write(dir.join("a-contract/Cargo.toml"), "[package]\nname = \"a-contract\"\n").unwrap();
        fs::write(dir.join("b-logic/Cargo.toml"), "[package]\nname = \"b-logic\"\n").unwrap();
        fs::write(dir.join("c-host/Cargo.toml"), "[package]\nname = \"c-host\"\n").unwrap();

        let found = discover_pactum_crates(&dir).unwrap();
        assert_eq!(found, vec!["a-contract", "b-logic"]);

        let single = dir.join("single");
        fs::create_dir_all(&single).unwrap();
        fs::write(single.join("Cargo.toml"), "[package]\nname = \"demo-contract\"\n").unwrap();
        assert_eq!(discover_pactum_crates(&single).unwrap(), vec!["demo-contract"]);

        let _ = fs::remove_dir_all(&dir);
    }
}
