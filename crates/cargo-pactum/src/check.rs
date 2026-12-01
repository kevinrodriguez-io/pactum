use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Args;
use syn::visit::{self, Visit};
use syn::{Attribute, ImplItemFn, Item, ItemFn, ItemMod, ItemTrait, ItemUse, Meta, Path as SynPath, TraitItemFn, UseTree};

const BANNED_IO_CRATES: &[&str] = &[
    "tokio",
    "axum",
    "hyper",
    "hyper-util",
    "reqwest",
    "rusqlite",
    "sqlx",
    "mio",
    "tonic",
    "actix-web",
    "warp",
    "async-std",
    "smol",
    "diesel",
    "sea-orm",
    "postgres",
    "tokio-postgres",
    "redis",
    "ureq",
    "poem",
    "rocket",
    "salvo",
    "tower-http",
];

const BANNED_STD_MODULES: &[&str] = &["fs", "net", "process", "env"];

const ALLOWED_FRONTMATTER_KEYS: &[&str] = &[
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
];

#[derive(Args, Debug, Clone)]
pub(crate) struct CheckArgs {
    /// Workspace or crate directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Path to the pactum skill directory
    #[arg(long)]
    pub skill: Option<PathBuf>,
    /// Package names to check (discovers `*-contract` and `*-logic` crates by default)
    #[arg(short = 'p', long = "package")]
    pub packages: Vec<String>,
}

fn check_cargo_tree_args(
    root: &Path,
    pkg: &str,
    extra: &[&str],
    banned_crates: &[String],
) -> Result<(), String> {
    let mut cmd_args = vec!["tree", "-p", pkg, "-e", "normal"];
    cmd_args.extend_from_slice(extra);
    let out = Command::new("cargo")
        .args(&cmd_args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run cargo tree for {pkg}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo {} failed: {}",
            cmd_args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let tree = String::from_utf8_lossy(&out.stdout);
    for banned in banned_crates {
        if tree.lines().any(|line| {
            line.contains(&format!(" {banned} v"))
                || line.starts_with(&format!("{banned} v"))
        }) {
            return Err(format!("pactum crate `{pkg}` pulls banned IO crate `{banned}`"));
        }
    }
    Ok(())
}

pub(crate) fn effective_banned_crates(cfg: Option<&crate::config::CheckConfig>) -> Vec<String> {
    let mut banned: Vec<String> = BANNED_IO_CRATES.iter().map(|s| (*s).to_string()).collect();
    if let Some(cfg) = cfg {
        for extra in &cfg.extra_banned_io_crates {
            if !banned.iter().any(|b| b == extra) {
                banned.push(extra.clone());
            }
        }
        banned.retain(|b| !cfg.allow_io_crates.iter().any(|a| a == b));
    }
    banned
}

pub(crate) fn extract_non_napi_features(crate_dir: &Path) -> Vec<String> {
    let Ok(raw) = fs::read_to_string(crate_dir.join("Cargo.toml")) else {
        return Vec::new();
    };
    let Ok(doc) = raw.parse::<toml_edit::DocumentMut>() else {
        return Vec::new();
    };
    let Some(features) = doc.get("features").and_then(|f| f.as_table_like()) else {
        return Vec::new();
    };
    features
        .iter()
        .map(|(k, _)| k.to_string())
        .filter(|name| name != "default" && name != "napi")
        .collect()
}

pub(crate) fn run_check_args(args: CheckArgs) -> Result<i32, String> {
    let root = args.dir;
    let skill_dir = args
        .skill
        .unwrap_or_else(|| root.join(".agents/skills/pactum"));
    let pactum_cfg = crate::config::load_optional_pactum_config(&root)?;
    let check_cfg = pactum_cfg.as_ref().map(|c| &c.check);
    let banned_crates = effective_banned_crates(check_cfg);
    let mut crates = args.packages;

    if crates.is_empty() {
        if let Some(cfg_crates) = check_cfg.filter(|c| !c.crates.is_empty()) {
            crates = cfg_crates.crates.clone();
        } else {
            crates = discover_pactum_crates(&root)?;
        }
    }
    if crates.is_empty() {
        return Err("no contract (`*-contract` / `contract`) or logic (`*-logic` / `logic`) crates found".to_string());
    }

    for pkg in &crates {
        let dir = find_crate_dir(&root, pkg);
        check_cargo_tree_args(&root, pkg, &[], &banned_crates)?;
        match dir.as_deref() {
            Some(crate_dir) => {
                let feats = extract_non_napi_features(crate_dir);
                if !feats.is_empty() {
                    let joined = feats.join(",");
                    check_cargo_tree_args(&root, pkg, &["--features", &joined], &banned_crates)?;
                }
            }
            None => {
                check_cargo_tree_args(&root, pkg, &["--all-features"], &banned_crates)?;
            }
        }
        if let Some(crate_dir) = dir {
            scan_dir_for_banned_ast(&crate_dir.join("src"), pkg)?;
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

    for dir in expand_workspace_member_dirs(root, &cargo_toml)? {
        if let Ok(content) = fs::read_to_string(dir.join("Cargo.toml")) {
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
    let member_dirs = expand_workspace_member_dirs(root, &cargo_toml).ok()?;
    for dir in member_dirs {
        if let Ok(content) = fs::read_to_string(dir.join("Cargo.toml")) {
            if extract_package_name(&content).as_deref() == Some(pkg) {
                return Some(dir);
            }
        }
    }
    None
}

fn read_toml_string_array(doc: &toml_edit::DocumentMut, section: &str, key: &str) -> Vec<String> {
    doc.get(section)
        .and_then(|s| s.as_table_like())
        .and_then(|t| t.get(key))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(str::trim))
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn extract_workspace_members(cargo_toml: &str) -> Vec<String> {
    let Ok(doc) = cargo_toml.parse::<toml_edit::DocumentMut>() else {
        return Vec::new();
    };
    read_toml_string_array(&doc, "workspace", "members")
}

pub(crate) fn extract_workspace_exclude(cargo_toml: &str) -> Vec<String> {
    let Ok(doc) = cargo_toml.parse::<toml_edit::DocumentMut>() else {
        return Vec::new();
    };
    read_toml_string_array(&doc, "workspace", "exclude")
}

fn normalize_rel_str(s: &str) -> String {
    let mut replaced = s.replace('\\', "/");
    while let Some(stripped) = replaced.strip_prefix("./") {
        replaced = stripped.to_string();
    }
    replaced.trim_end_matches('/').to_string()
}

pub(crate) fn expand_workspace_member_dirs(
    root: &Path,
    cargo_toml: &str,
) -> Result<Vec<PathBuf>, String> {
    let members = extract_workspace_members(cargo_toml);
    let excludes = extract_workspace_exclude(cargo_toml);
    let exclude_patterns: Vec<glob::Pattern> = excludes
        .iter()
        .map(|pat| {
            let norm = normalize_rel_str(pat);
            glob::Pattern::new(&norm)
                .map_err(|e| format!("invalid workspace exclude glob `{pat}`: {e}"))
        })
        .collect::<Result<_, _>>()?;

    let canon_root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut dirs = Vec::new();
    let mut seen = BTreeSet::new();
    let is_excluded = |candidate: &Path| -> bool {
        let canon_cand = fs::canonicalize(candidate).unwrap_or_else(|_| candidate.to_path_buf());
        let rel = canon_cand
            .strip_prefix(&canon_root)
            .or_else(|_| candidate.strip_prefix(root))
            .unwrap_or(candidate);
        let trimmed = normalize_rel_str(&rel.to_string_lossy());
        let mut prefix = trimmed.as_str();
        while !prefix.is_empty() {
            if exclude_patterns.iter().any(|p| p.matches(prefix)) {
                return true;
            }
            match prefix.rfind('/') {
                Some(idx) => prefix = &prefix[..idx],
                None => break,
            }
        }
        false
    };

    for entry in members {
        let norm_entry = normalize_rel_str(&entry);
        let has_glob =
            norm_entry.contains('*') || norm_entry.contains('?') || norm_entry.contains('[');
        if has_glob {
            let glob_root = crate::idl::strip_windows_verbatim(&canon_root);
            let escaped_root =
                glob::Pattern::escape(&glob_root.to_string_lossy().replace('\\', "/"));
            let pattern = format!("{}/{}", escaped_root.trim_end_matches('/'), norm_entry);
            let paths = glob::glob(&pattern)
                .map_err(|e| format!("invalid workspace member glob `{entry}`: {e}"))?;
            let mut matched = Vec::new();
            for p in paths {
                let p = p.map_err(|e| format!("glob expansion error for `{entry}`: {e}"))?;
                let canon_p = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
                if canon_p.is_dir() && canon_p.join("Cargo.toml").exists() && !is_excluded(&canon_p)
                {
                    matched.push(canon_p);
                }
            }
            matched.sort();
            for p in matched {
                if seen.insert(p.clone()) {
                    dirs.push(p);
                }
            }
        } else {
            let p = fs::canonicalize(canon_root.join(&norm_entry))
                .unwrap_or_else(|_| canon_root.join(&norm_entry));
            if !is_excluded(&p) && seen.insert(p.clone()) {
                dirs.push(p);
            }
        }
    }

    Ok(dirs)
}

pub(crate) fn extract_package_name(cargo_toml: &str) -> Option<String> {
    let doc = cargo_toml.parse::<toml_edit::DocumentMut>().ok()?;
    doc.get("package")?
        .as_table_like()?
        .get("name")?
        .as_str()
        .map(ToString::to_string)
}

fn meta_is_cfg_test(meta: &Meta) -> bool {
    match meta {
        Meta::Path(p) => p.is_ident("test"),
        Meta::List(list) if list.path.is_ident("all") => {
            let Ok(nested) = list.parse_args_with(
                syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
            ) else {
                return false;
            };
            nested.iter().any(meta_is_cfg_test)
        }
        _ => false,
    }
}

fn has_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("cfg") {
            return false;
        }
        let Ok(meta) = attr.parse_args::<Meta>() else {
            return false;
        };
        meta_is_cfg_test(&meta)
    })
}

fn scan_dir_for_banned_ast(dir: &Path, pkg: &str) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            scan_dir_for_banned_ast(&path, pkg)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            check_rust_source_for_banned_ast(&text, &path, pkg)?;
        }
    }
    Ok(())
}

pub(crate) fn check_rust_source_for_banned_ast(
    source: &str,
    path: &Path,
    pkg: &str,
) -> Result<(), String> {
    let file = syn::parse_file(source)
        .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
    let mut visitor = BannedAstVisitor {
        pkg,
        path,
        error: None,
    };
    visitor.visit_file(&file);
    if let Some(err) = visitor.error {
        return Err(err);
    }
    Ok(())
}

struct BannedAstVisitor<'a> {
    pkg: &'a str,
    path: &'a Path,
    error: Option<String>,
}

impl<'a> BannedAstVisitor<'a> {
    fn set_err(&mut self, token: &str) {
        if self.error.is_none() {
            self.error = Some(format!(
                "contract/logic crate `{}` contains banned IO or handler/router token `{}` in {}",
                self.pkg,
                token,
                self.path.display(),
            ));
        }
    }

    fn check_use_tree(&mut self, tree: &UseTree, prefix: &mut Vec<String>) {
        if self.error.is_some() {
            return;
        }
        match tree {
            UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                if prefix.len() == 2
                    && prefix[0] == "std"
                    && BANNED_STD_MODULES.contains(&prefix[1].as_str())
                {
                    self.set_err(&format!("std::{}", prefix[1]));
                    prefix.pop();
                    return;
                }
                self.check_use_tree(&p.tree, prefix);
                prefix.pop();
            }
            UseTree::Name(n) => {
                prefix.push(n.ident.to_string());
                if prefix.len() >= 2
                    && prefix[0] == "std"
                    && BANNED_STD_MODULES.contains(&prefix[1].as_str())
                {
                    self.set_err(&format!("std::{}", prefix[1]));
                }
                prefix.pop();
            }
            UseTree::Rename(r) => {
                prefix.push(r.ident.to_string());
                if prefix.len() >= 2
                    && prefix[0] == "std"
                    && BANNED_STD_MODULES.contains(&prefix[1].as_str())
                {
                    self.set_err(&format!("std::{}", prefix[1]));
                }
                prefix.pop();
            }
            UseTree::Glob(_) => {
                if prefix.len() >= 2
                    && prefix[0] == "std"
                    && BANNED_STD_MODULES.contains(&prefix[1].as_str())
                {
                    self.set_err(&format!("std::{}", prefix[1]));
                }
            }
            UseTree::Group(group) => {
                for item in &group.items {
                    self.check_use_tree(item, prefix);
                    if self.error.is_some() {
                        break;
                    }
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for BannedAstVisitor<'_> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        if has_cfg_test(&file.attrs) {
            return;
        }
        visit::visit_file(self, file);
    }

    fn visit_item(&mut self, item: &'ast Item) {
        if self.error.is_some() {
            return;
        }
        let attrs = match item {
            Item::Const(i) => &i.attrs,
            Item::Enum(i) => &i.attrs,
            Item::ExternCrate(i) => &i.attrs,
            Item::Fn(i) => &i.attrs,
            Item::ForeignMod(i) => &i.attrs,
            Item::Impl(i) => &i.attrs,
            Item::Macro(i) => &i.attrs,
            Item::Mod(i) => &i.attrs,
            Item::Static(i) => &i.attrs,
            Item::Struct(i) => &i.attrs,
            Item::Trait(i) => &i.attrs,
            Item::TraitAlias(i) => &i.attrs,
            Item::Type(i) => &i.attrs,
            Item::Union(i) => &i.attrs,
            Item::Use(i) => &i.attrs,
            _ => &[][..],
        };
        if has_cfg_test(attrs) {
            return;
        }
        visit::visit_item(self, item);
    }

    fn visit_item_use(&mut self, item_use: &'ast ItemUse) {
        if self.error.is_some() {
            return;
        }
        let mut prefix = Vec::new();
        self.check_use_tree(&item_use.tree, &mut prefix);
        visit::visit_item_use(self, item_use);
    }

    fn visit_item_trait(&mut self, item_trait: &'ast ItemTrait) {
        if item_trait.ident == "Controller" {
            self.set_err("trait Controller");
            return;
        }
        visit::visit_item_trait(self, item_trait);
    }

    fn visit_item_fn(&mut self, item_fn: &'ast ItemFn) {
        let name = item_fn.sig.ident.to_string();
        if name == "dispatch" || name == "ws_channel" {
            self.set_err(&format!("fn {name}"));
            return;
        }
        visit::visit_item_fn(self, item_fn);
    }

    fn visit_impl_item_fn(&mut self, item_fn: &'ast ImplItemFn) {
        if has_cfg_test(&item_fn.attrs) {
            return;
        }
        let name = item_fn.sig.ident.to_string();
        if name == "dispatch" || name == "ws_channel" {
            self.set_err(&format!("fn {name}"));
            return;
        }
        visit::visit_impl_item_fn(self, item_fn);
    }

    fn visit_trait_item_fn(&mut self, item_fn: &'ast TraitItemFn) {
        if has_cfg_test(&item_fn.attrs) {
            return;
        }
        let name = item_fn.sig.ident.to_string();
        if name == "dispatch" || name == "ws_channel" {
            self.set_err(&format!("fn {name}"));
            return;
        }
        visit::visit_trait_item_fn(self, item_fn);
    }

    fn visit_item_mod(&mut self, item_mod: &'ast ItemMod) {
        if item_mod.ident == "ws_channel" {
            self.set_err("mod ws_channel");
            return;
        }
        visit::visit_item_mod(self, item_mod);
    }

    fn visit_path(&mut self, path: &'ast SynPath) {
        if self.error.is_some() {
            return;
        }
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segs.len() >= 2 && segs[0] == "std" && BANNED_STD_MODULES.contains(&segs[1].as_str()) {
            self.set_err(&format!("std::{}", segs[1]));
            return;
        }
        visit::visit_path(self, path);
    }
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
    fn discovers_workspace_with_globs_and_excludes() {
        let dir = env::temp_dir().join(format!("pactum-cli-discover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("crates/a-contract")).unwrap();
        fs::create_dir_all(dir.join("crates/b-logic")).unwrap();
        fs::create_dir_all(dir.join("crates/c-host")).unwrap();
        fs::create_dir_all(dir.join("crates/skip-contract")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/*\"]\nexclude = [\"crates/skip-contract\"]\n",
        )
        .unwrap();
        fs::write(dir.join("crates/a-contract/Cargo.toml"), "[package]\nname = \"a-contract\"\n").unwrap();
        fs::write(dir.join("crates/b-logic/Cargo.toml"), "[package]\nname = \"b-logic\"\n").unwrap();
        fs::write(dir.join("crates/c-host/Cargo.toml"), "[package]\nname = \"c-host\"\n").unwrap();
        fs::write(dir.join("crates/skip-contract/Cargo.toml"), "[package]\nname = \"skip-contract\"\n").unwrap();

        let found = discover_pactum_crates(&dir).unwrap();
        assert_eq!(found, vec!["a-contract", "b-logic"]);
        assert!(find_crate_dir(&dir, "skip-contract").is_none());

        let single = dir.join("single");
        fs::create_dir_all(&single).unwrap();
        fs::write(single.join("Cargo.toml"), "[package]\nname = \"demo-contract\"\n").unwrap();
        assert_eq!(discover_pactum_crates(&single).unwrap(), vec!["demo-contract"]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exclude_handles_dot_slash_prefix_and_directory_subtrees() {
        let dir = env::temp_dir().join(format!("pactum-cli-excl-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("crates/keep-contract")).unwrap();
        fs::create_dir_all(dir.join("vendor/sub-contract")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/*\", \"vendor/*\"]\nexclude = [\"./vendor\"]\n",
        )
        .unwrap();
        fs::write(
            dir.join("crates/keep-contract/Cargo.toml"),
            "[package]\nname = \"keep-contract\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("vendor/sub-contract/Cargo.toml"),
            "[package]\nname = \"sub-contract\"\n",
        )
        .unwrap();

        let dotted_root = dir.join(".").join(".");
        assert_eq!(discover_pactum_crates(&dotted_root).unwrap(), vec!["keep-contract"]);
        assert!(find_crate_dir(&dotted_root, "sub-contract").is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_non_napi_features_omits_default_and_napi() {
        let dir = env::temp_dir().join(format!("pactum-cli-feats-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"demo-contract\"\n\n[features]\ndefault = []\nuniffi = []\nserver = []\nclient = []\nnapi = [\"tokio\"]\n",
        )
        .unwrap();

        let feats = extract_non_napi_features(&dir);
        assert_eq!(feats, vec!["uniffi", "server", "client"]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_config_allows_and_extends_banned_io_crates() {
        let cfg = crate::config::CheckConfig {
            allow_io_crates: vec!["ureq".to_string()],
            extra_banned_io_crates: vec!["custom-io".to_string()],
            crates: vec![],
        };
        let eff = effective_banned_crates(Some(&cfg));
        assert!(!eff.iter().any(|b| b == "ureq"));
        assert!(eff.iter().any(|b| b == "custom-io"));
        assert!(eff.iter().any(|b| b == "tokio"));
    }

    #[test]
    fn ast_checker_ignores_comments_strings_tests_and_domain_identifiers() {
        let src = r#"
            // Do not use Controller, dispatch, ws_channel, or std::fs here!
            pub struct GameController {
                pub dispatch_date: String,
                pub label: &'static str,
            }

            pub fn dispatch_order() -> &'static str {
                "trait Controller; std::fs::read_to_string; fn ws_channel() {}"
            }

            #[cfg(test)]
            mod tests {
                use std::fs;
                use std::process::Command;

                trait Controller {}
                fn dispatch() {}
                mod ws_channel {}
                fn check() {
                    let _ = fs::metadata(".");
                    let _ = Command::new("true");
                }
            }
        "#;
        check_rust_source_for_banned_ast(src, Path::new("lib.rs"), "demo-contract").unwrap();

        let inner_cfg_test = r#"
            #![cfg(test)]
            use std::fs;
            fn dispatch() {}
        "#;
        check_rust_source_for_banned_ast(inner_cfg_test, Path::new("tests.rs"), "demo-contract")
            .unwrap();
    }

    #[test]
    fn ast_checker_rejects_banned_io_and_handler_constructs() {
        let cases = [
            ("use std::fs;", "std::fs"),
            ("use ::std::{io, net::TcpStream};", "std::net"),
            ("pub fn f() { let _ = std::process::Command::new(\"ls\"); }", "std::process"),
            ("pub fn f() -> Option<String> { std::env::var(\"HOME\").ok() }", "std::env"),
            ("pub trait Controller { fn run(&self); }", "trait Controller"),
            ("pub fn dispatch() {}", "fn dispatch"),
            ("pub fn ws_channel() {}", "fn ws_channel"),
            ("pub mod ws_channel {}", "mod ws_channel"),
        ];
        for (src, expected) in cases {
            let err = check_rust_source_for_banned_ast(src, Path::new("lib.rs"), "demo-contract")
                .expect_err(&format!("expected failure for `{src}`"));
            assert!(
                err.contains(expected),
                "expected `{expected}` in error `{err}`"
            );
        }
    }
}
