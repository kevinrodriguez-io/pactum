use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct PactumConfig {
    pub targets: Vec<TargetConfig>,
    pub artifacts: Vec<ArtifactConfig>,
    pub check: CheckConfig,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ArtifactConfig {
    pub kind: String,
    pub crate_name: Option<String>,
    pub dir: Option<PathBuf>,
    pub features: Vec<String>,
    pub out: PathBuf,
    pub types_import: Option<String>,
    pub runtime_import: Option<String>,
    pub routes: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TargetConfig {
    pub lang: String,
    pub crate_name: Option<String>,
    pub out: Option<PathBuf>,
    pub lib_out: Option<PathBuf>,
    pub dir: Option<PathBuf>,
    pub config: Option<PathBuf>,
    pub features: Vec<String>,
    pub release: bool,
    pub no_copy_lib: bool,
    pub no_format: bool,
    pub python: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CheckConfig {
    pub allow_io_crates: Vec<String>,
    pub extra_banned_io_crates: Vec<String>,
    pub crates: Vec<String>,
}

pub(crate) fn load_pactum_config(path: &Path) -> Result<PactumConfig, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    parse_pactum_config(&raw).map_err(|e| format!("invalid {}: {e}", path.display()))
}

pub(crate) fn load_optional_pactum_config(dir: &Path) -> Result<Option<PactumConfig>, String> {
    let path = dir.join("pactum.toml");
    if !path.exists() {
        return Ok(None);
    }
    load_pactum_config(&path).map(Some)
}

fn read_str_list(table: &dyn toml_edit::TableLike, keys: &[&str]) -> Result<Vec<String>, String> {
    for &key in keys {
        if let Some(item) = table.get(key) {
            let arr = item
                .as_array()
                .ok_or_else(|| format!("`{key}` must be an array of strings"))?;
            let mut out = Vec::new();
            for val in arr.iter() {
                let s = val
                    .as_str()
                    .ok_or_else(|| format!("elements of `{key}` must be strings"))?;
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    out.push(trimmed.to_string());
                }
            }
            return Ok(out);
        }
    }
    Ok(Vec::new())
}

fn read_opt_str(table: &dyn toml_edit::TableLike, keys: &[&str]) -> Result<Option<String>, String> {
    for &key in keys {
        if let Some(item) = table.get(key) {
            let s = item
                .as_str()
                .ok_or_else(|| format!("`{key}` must be a string"))?;
            return Ok(Some(s.to_string()));
        }
    }
    Ok(None)
}

fn read_bool(table: &dyn toml_edit::TableLike, keys: &[&str]) -> Result<bool, String> {
    for &key in keys {
        if let Some(item) = table.get(key) {
            return item
                .as_bool()
                .ok_or_else(|| format!("`{key}` must be a boolean"));
        }
    }
    Ok(false)
}

fn canonical_artifact_kind(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "idl" => Some("idl"),
        "json-schema" | "json_schema" => Some("json-schema"),
        "openapi" => Some("openapi"),
        "agent-tools" | "agent_tools" => Some("agent-tools"),
        "typescript" | "ts" => Some("typescript"),
        "typescript-client" | "typescript_client" | "ts-client" | "ts_client" => {
            Some("typescript-client")
        }
        _ => None,
    }
}

pub(crate) fn parse_pactum_config(raw: &str) -> Result<PactumConfig, String> {
    let doc = raw
        .parse::<toml_edit::DocumentMut>()
        .map_err(|e| format!("TOML parse error: {e}"))?;

    let mut cfg = PactumConfig::default();

    for (k, _) in doc.iter() {
        if !matches!(k, "check" | "target" | "artifact") {
            return Err(format!(
                "unknown top-level key `{k}` in pactum.toml (expected `[check]`, `[[target]]`, or `[[artifact]]`)"
            ));
        }
    }

    if let Some(check_item) = doc.get("check") {
        let check_tbl = check_item
            .as_table_like()
            .ok_or("`[check]` must be a table")?;
        for (k, _) in check_tbl.iter() {
            if !matches!(
                k,
                "allow_io_crates"
                    | "allow-io-crates"
                    | "extra_banned_io_crates"
                    | "extra-banned-io-crates"
                    | "crates"
            ) {
                return Err(format!("unknown key `{k}` in `[check]`"));
            }
        }
        cfg.check.allow_io_crates =
            read_str_list(check_tbl, &["allow_io_crates", "allow-io-crates"])?;
        cfg.check.extra_banned_io_crates =
            read_str_list(check_tbl, &["extra_banned_io_crates", "extra-banned-io-crates"])?;
        cfg.check.crates = read_str_list(check_tbl, &["crates"])?;
    }

    if let Some(targets_item) = doc.get("target") {
        let arr = targets_item
            .as_array_of_tables()
            .ok_or("`[[target]]` must be an array of tables")?;
        for (idx, tbl) in arr.iter().enumerate() {
            for (k, _) in tbl.iter() {
                if !matches!(
                    k,
                    "lang"
                        | "crate"
                        | "crate_name"
                        | "crate-name"
                        | "out"
                        | "lib_out"
                        | "lib-out"
                        | "dir"
                        | "config"
                        | "features"
                        | "release"
                        | "no_copy_lib"
                        | "no-copy-lib"
                        | "no_format"
                        | "no-format"
                        | "python"
                ) {
                    return Err(format!("unknown key `{k}` in `[[target]]` entry #{idx}"));
                }
            }
            let lang = read_opt_str(tbl, &["lang"])?
                .ok_or_else(|| format!("`[[target]]` entry #{idx} is missing required `lang`"))?;
            let crate_name = read_opt_str(tbl, &["crate", "crate_name", "crate-name"])?;
            let out = read_opt_str(tbl, &["out"])?.map(PathBuf::from);
            let lib_out = read_opt_str(tbl, &["lib_out", "lib-out"])?.map(PathBuf::from);
            let dir = read_opt_str(tbl, &["dir"])?.map(PathBuf::from);
            let config = read_opt_str(tbl, &["config"])?.map(PathBuf::from);
            let features = read_str_list(tbl, &["features"])?;
            let release = read_bool(tbl, &["release"])?;
            let no_copy_lib = read_bool(tbl, &["no_copy_lib", "no-copy-lib"])?;
            let no_format = read_bool(tbl, &["no_format", "no-format"])?;
            let python = read_opt_str(tbl, &["python"])?;
            cfg.targets.push(TargetConfig {
                lang: lang.to_ascii_lowercase(),
                crate_name,
                out,
                lib_out,
                dir,
                config,
                features,
                release,
                no_copy_lib,
                no_format,
                python,
            });
        }
    }

    if let Some(artifacts_item) = doc.get("artifact") {
        let arr = artifacts_item
            .as_array_of_tables()
            .ok_or("`[[artifact]]` must be an array of tables")?;
        for (idx, tbl) in arr.iter().enumerate() {
            for (k, _) in tbl.iter() {
                if !matches!(
                    k,
                    "kind"
                        | "crate"
                        | "crate_name"
                        | "crate-name"
                        | "dir"
                        | "features"
                        | "out"
                        | "types_import"
                        | "types-import"
                        | "runtime_import"
                        | "runtime-import"
                        | "routes"
                ) {
                    return Err(format!("unknown key `{k}` in `[[artifact]]` entry #{idx}"));
                }
            }
            let raw_kind = read_opt_str(tbl, &["kind"])?
                .ok_or_else(|| format!("`[[artifact]]` entry #{idx} is missing required `kind`"))?;
            let kind = canonical_artifact_kind(&raw_kind).ok_or_else(|| {
                format!(
                    "`[[artifact]]` entry #{idx} has unsupported kind `{raw_kind}` (expected idl, json-schema, openapi, agent-tools, typescript, or typescript-client)"
                )
            })?;
            let out_str = read_opt_str(tbl, &["out"])?
                .ok_or_else(|| format!("`[[artifact]]` entry #{idx} is missing required `out`"))?;
            let crate_name = read_opt_str(tbl, &["crate", "crate_name", "crate-name"])?;
            let dir = read_opt_str(tbl, &["dir"])?.map(PathBuf::from);
            let features = read_str_list(tbl, &["features"])?;
            let types_import = read_opt_str(tbl, &["types_import", "types-import"])?;
            let runtime_import = read_opt_str(tbl, &["runtime_import", "runtime-import"])?;
            let routes = read_opt_str(tbl, &["routes"])?.map(PathBuf::from);
            cfg.artifacts.push(ArtifactConfig {
                kind: kind.to_string(),
                crate_name,
                dir,
                features,
                out: PathBuf::from(out_str),
                types_import,
                runtime_import,
                routes,
            });
        }
    }

    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_targets_and_check_config() {
        let raw = r#"
            [check]
            allow_io_crates = ["ureq"]
            extra-banned-io-crates = ["custom-db"]
            crates = ["shop-contract"]

            [[target]]
            lang = "python"
            crate = "shop-contract"
            features = ["server"]
            out = "backend/generated"

            [[target]]
            lang = "cs"
            crate = "shop-contract"
            out = "aspnet/Generated"
            lib-out = "aspnet/native"
            no-format = true

            [[target]]
            lang = "wasm"
            dir = "frontend"
            release = true
        "#;
        let cfg = parse_pactum_config(raw).unwrap();
        assert_eq!(cfg.check.allow_io_crates, vec!["ureq"]);
        assert_eq!(cfg.check.extra_banned_io_crates, vec!["custom-db"]);
        assert_eq!(cfg.check.crates, vec!["shop-contract"]);
        assert_eq!(cfg.targets.len(), 3);
        assert_eq!(cfg.targets[0].lang, "python");
        assert_eq!(cfg.targets[0].features, vec!["server"]);
        assert_eq!(cfg.targets[1].lib_out, Some(PathBuf::from("aspnet/native")));
        assert!(cfg.targets[1].no_format);
        assert!(cfg.targets[2].release);
        assert_eq!(cfg.targets[2].dir, Some(PathBuf::from("frontend")));
    }

    #[test]
    fn rejects_target_missing_lang() {
        let err = parse_pactum_config("[[target]]\ncrate = \"shop-contract\"\n").unwrap_err();
        assert!(err.contains("missing required `lang`"), "got: {err}");
    }

    #[test]
    fn rejects_unknown_keys_and_supports_crate_name_alias() {
        let cfg = parse_pactum_config("[[target]]\nlang = \"rust\"\ncrate-name = \"shop\"\n").unwrap();
        assert_eq!(cfg.targets[0].crate_name.as_deref(), Some("shop"));

        let top = parse_pactum_config("[targets]\nfoo = 1\n").unwrap_err();
        assert!(top.contains("unknown top-level key `targets`"), "got: {top}");

        let chk = parse_pactum_config("[check]\nallow_io = []\n").unwrap_err();
        assert!(chk.contains("unknown key `allow_io`"), "got: {chk}");

        let tgt = parse_pactum_config("[[target]]\nlang = \"python\"\nbogus = 1\n").unwrap_err();
        assert!(tgt.contains("unknown key `bogus`"), "got: {tgt}");
    }

    #[test]
    fn parses_and_validates_artifact_entries() {
        let raw = r#"
            [[artifact]]
            kind = "ts-client"
            crate = "contacts-contract"
            out = "frontend/src/api.generated.ts"
            types-import = "./types"
            runtime-import = "pactum-client"

            [[artifact]]
            kind = "openapi"
            crate = "contacts-contract"
            out = "docs/openapi.json"
            routes = "docs/routes.json"
        "#;
        let cfg = parse_pactum_config(raw).unwrap();
        assert_eq!(cfg.artifacts.len(), 2);
        assert_eq!(cfg.artifacts[0].kind, "typescript-client");
        assert_eq!(
            cfg.artifacts[0].types_import.as_deref(),
            Some("./types")
        );
        assert_eq!(cfg.artifacts[1].kind, "openapi");
        assert_eq!(
            cfg.artifacts[1].routes,
            Some(PathBuf::from("docs/routes.json"))
        );

        let missing_kind = parse_pactum_config("[[artifact]]\nout = \"a.json\"\n").unwrap_err();
        assert!(missing_kind.contains("missing required `kind`"), "got: {missing_kind}");

        let missing_out = parse_pactum_config("[[artifact]]\nkind = \"idl\"\n").unwrap_err();
        assert!(missing_out.contains("missing required `out`"), "got: {missing_out}");

        let bad_kind =
            parse_pactum_config("[[artifact]]\nkind = \"xml\"\nout = \"a.xml\"\n").unwrap_err();
        assert!(bad_kind.contains("unsupported kind `xml`"), "got: {bad_kind}");

        let unknown_key =
            parse_pactum_config("[[artifact]]\nkind = \"idl\"\nout = \"a.json\"\nfoo = 1\n")
                .unwrap_err();
        assert!(unknown_key.contains("unknown key `foo`"), "got: {unknown_key}");
    }
}
