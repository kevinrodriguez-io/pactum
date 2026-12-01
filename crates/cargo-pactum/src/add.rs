use std::fs;
use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};
use heck::{ToSnakeCase, ToUpperCamelCase};

use crate::check::{discover_pactum_crates, find_crate_dir, is_contract_crate_name};

#[derive(ValueEnum, Debug, Clone, Copy)]
pub(crate) enum AddKind {
    Model,
    Operation,
    Command,
    Rule,
    Logic,
}

impl AddKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Operation => "operation",
            Self::Command => "command",
            Self::Rule => "rule",
            Self::Logic => "logic",
        }
    }
}

#[derive(Args, Debug, Clone)]
pub(crate) struct AddArgs {
    /// Item kind to add (model, operation, command, rule, logic)
    #[arg(value_enum)]
    pub kind: AddKind,
    /// Item name
    pub name: String,
    /// Workspace directory
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Target contract crate name
    #[arg(long = "crate", short = 'p')]
    pub crate_name: Option<String>,
    /// Comma-separated field definitions (`name:Type,...`)
    #[arg(long)]
    pub fields: Option<String>,
    /// HTTP method for `operation` (GET|POST|PUT|PATCH|DELETE)
    #[arg(long)]
    pub method: Option<String>,
    /// Route path for `operation` (must start with `/`)
    #[arg(long)]
    pub path: Option<String>,
    /// Request body struct name for `operation`
    #[arg(long)]
    pub body: Option<String>,
    /// Response view struct name for `operation`
    #[arg(long)]
    pub response: Option<String>,
    /// Success HTTP status code for `operation`
    #[arg(long)]
    pub status: Option<u16>,
    /// Path-parameter struct name for `operation` (`params <Type>` clause)
    #[arg(long)]
    pub params: Option<String>,
    /// Query-string struct name for `operation` (`query <Type>` clause)
    #[arg(long)]
    pub query: Option<String>,
    /// Header struct name for `operation` (`headers <Type>` clause)
    #[arg(long)]
    pub headers: Option<String>,
    /// Comma-separated declared error statuses (400..=599) for `operation`
    #[arg(long, value_delimiter = ',')]
    pub errors: Vec<u16>,
    /// Reply type name for `command`
    #[arg(long)]
    pub reply: Option<String>,
    /// Command enum name for `command`
    #[arg(long = "enum")]
    pub cmd_enum: Option<String>,
    /// Target Rust type for `rule`
    #[arg(long = "type", default_value = "String")]
    pub rule_type: String,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct OpExtras {
    pub params: Option<String>,
    pub query: Option<String>,
    pub headers: Option<String>,
    pub errors: Vec<u16>,
}

pub(crate) fn run_add_args(args: AddArgs) -> Result<i32, String> {
    if !matches!(args.kind, AddKind::Operation) {
        let mut bad_flags = Vec::new();
        if args.method.is_some() {
            bad_flags.push("--method");
        }
        if args.path.is_some() {
            bad_flags.push("--path");
        }
        if args.body.is_some() {
            bad_flags.push("--body");
        }
        if args.response.is_some() {
            bad_flags.push("--response");
        }
        if args.status.is_some() {
            bad_flags.push("--status");
        }
        if args.params.is_some() {
            bad_flags.push("--params");
        }
        if args.query.is_some() {
            bad_flags.push("--query");
        }
        if args.headers.is_some() {
            bad_flags.push("--headers");
        }
        if !args.errors.is_empty() {
            bad_flags.push("--errors");
        }
        if !bad_flags.is_empty() {
            return Err(format!(
                "{} can only be used with `cargo pactum add operation` (got `add {}`)",
                bad_flags.join(", "),
                args.kind.as_str()
            ));
        }
    }
    if let Some(bad) = args.errors.iter().find(|c| !(400..=599).contains(*c)) {
        return Err(format!("`--errors` status `{bad}` must be in 400..=599"));
    }
    let crate_dir = resolve_contract_dir(&args.dir, args.crate_name.as_deref())?;
    let lib_rs = crate_dir.join("src/lib.rs");
    if !lib_rs.exists() {
        return Err(format!("missing {}", lib_rs.display()));
    }

    let kind = args.kind.as_str();
    let name = &args.name;
    match args.kind {
        AddKind::Model => add_model(&lib_rs, name, args.fields.as_deref())?,
        AddKind::Operation => add_operation(
            &lib_rs,
            name,
            args.method.as_deref().unwrap_or("GET"),
            args.path
                .as_deref()
                .ok_or("`add operation` requires `--path \"/...\"`")?,
            args.body.as_deref(),
            args.response.as_deref(),
            args.status,
            &OpExtras {
                params: args.params.clone(),
                query: args.query.clone(),
                headers: args.headers.clone(),
                errors: args.errors.clone(),
            },
        )?,
        AddKind::Command => add_command(
            &lib_rs,
            name,
            args.reply
                .as_deref()
                .ok_or("`add command` requires `--reply <ReplyType>`")?,
            args.cmd_enum.as_deref(),
            args.fields.as_deref(),
        )?,
        AddKind::Rule => add_rule(&lib_rs, name, &args.rule_type)?,
        AddKind::Logic => add_logic(&crate_dir, name)?,
    }

    println!("updated {} ({kind} `{name}`)", lib_rs.display());
    Ok(0)
}

fn resolve_contract_dir(root: &Path, pkg_override: Option<&str>) -> Result<PathBuf, String> {
    if let Some(pkg) = pkg_override {
        return find_crate_dir(root, pkg)
            .ok_or_else(|| format!("contract crate `{pkg}` not found in {}", root.display()));
    }
    let found: Vec<String> = discover_pactum_crates(root)?
        .into_iter()
        .filter(|c| is_contract_crate_name(c))
        .collect();
    match found.as_slice() {
        [] => Err(format!(
            "no contract crate found in {} (run `cargo pactum init` first or pass `--crate`)",
            root.display()
        )),
        [one] => find_crate_dir(root, one)
            .ok_or_else(|| format!("missing directory for `{one}`")),
        many => Err(format!(
            "multiple contract crates found ({}); specify one with `--crate`",
            many.join(", ")
        )),
    }
}

fn add_model(lib_rs: &Path, name: &str, fields: Option<&str>) -> Result<(), String> {
    let mut src = fs::read_to_string(lib_rs)
        .map_err(|e| format!("failed to read {}: {e}", lib_rs.display()))?;
    let struct_name = name.to_upper_camel_case();
    if type_exists(&src, &struct_name) {
        return Err(format!("type `{struct_name}` already exists in {}", lib_rs.display()));
    }
    let snippet = render_struct(&struct_name, fields);
    src = insert_before_contract(&src, &snippet)?;
    src = ensure_contract_list_item(&src, "models", &struct_name)?;
    fs::write(lib_rs, src).map_err(|e| format!("failed to write {}: {e}", lib_rs.display()))
}

#[allow(clippy::too_many_arguments)]
fn add_operation(
    lib_rs: &Path,
    name: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
    response: Option<&str>,
    status: Option<u16>,
    extras: &OpExtras,
) -> Result<(), String> {
    let mut src = fs::read_to_string(lib_rs)
        .map_err(|e| format!("failed to read {}: {e}", lib_rs.display()))?;
    let op_name = name.to_snake_case();
    let method_upper = method.to_ascii_uppercase();
    let status_code = status.unwrap_or(match method_upper.as_str() {
        "POST" => 201,
        _ => 200,
    });
    let resp_name = response
        .map(|r| r.to_string())
        .unwrap_or_else(|| format!("{}View", op_name.to_upper_camel_case()));

    if let Some(body_ty) = body {
        if !type_exists(&src, body_ty) {
            let snippet = render_struct(body_ty, None);
            src = insert_before_contract(&src, &snippet)?;
        }
    }
    if !type_exists(&src, &resp_name) {
        let snippet = render_struct(&resp_name, Some("ok:bool"));
        src = insert_before_contract(&src, &snippet)?;
    }

    if let Some(params_ty) = extras.params.as_deref() {
        if !type_exists(&src, params_ty) {
            let snippet = render_params_struct(params_ty, &path_placeholders(path));
            src = insert_before_contract(&src, &snippet)?;
        }
    }
    for ty in [extras.query.as_deref(), extras.headers.as_deref()]
        .into_iter()
        .flatten()
    {
        if !type_exists(&src, ty) {
            let snippet = render_struct(ty, None);
            src = insert_before_contract(&src, &snippet)?;
        }
    }

    let mut op_entry = match body {
        Some(b) => format!("{op_name}({b}) -> {resp_name} @ {method_upper} \"{path}\" = {status_code}"),
        None => format!("{op_name}() -> {resp_name} @ {method_upper} \"{path}\" = {status_code}"),
    };
    if let Some(p) = extras.params.as_deref() {
        op_entry.push_str(&format!(" params {p}"));
    }
    if let Some(q) = extras.query.as_deref() {
        op_entry.push_str(&format!(" query {q}"));
    }
    if let Some(h) = extras.headers.as_deref() {
        op_entry.push_str(&format!(" headers {h}"));
    }
    if !extras.errors.is_empty() {
        let mut unique: Vec<u16> = Vec::new();
        for code in &extras.errors {
            if !unique.contains(code) {
                unique.push(*code);
            }
        }
        let codes = unique
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        op_entry.push_str(&format!(" errors [{codes}]"));
    }
    src = ensure_contract_list_item(&src, "operations", &op_entry)?;
    fs::write(lib_rs, src).map_err(|e| format!("failed to write {}: {e}", lib_rs.display()))
}

fn add_command(
    lib_rs: &Path,
    variant_name: &str,
    reply_ty: &str,
    cmd_enum_opt: Option<&str>,
    fields: Option<&str>,
) -> Result<(), String> {
    let mut src = fs::read_to_string(lib_rs)
        .map_err(|e| format!("failed to read {}: {e}", lib_rs.display()))?;
    let variant = variant_name.to_upper_camel_case();

    if !type_exists(&src, reply_ty) {
        let snippet = render_struct(reply_ty, Some("ok:bool"));
        src = insert_before_contract(&src, &snippet)?;
    }

    let target_enum = cmd_enum_opt
        .map(|s| s.to_string())
        .or_else(|| find_command_enum(&src))
        .unwrap_or_else(|| "Command".to_string());

    let variant_block = render_command_variant(&variant, reply_ty, fields);

    if let Some(enum_pos) = src.find(&format!("enum {target_enum}")) {
        let brace_open = src[enum_pos..]
            .find('{')
            .map(|o| enum_pos + o)
            .ok_or_else(|| format!("malformed enum `{target_enum}`"))?;
        let brace_close = find_matching_delim(&src, brace_open, '{', '}')
            .ok_or_else(|| format!("unclosed enum `{target_enum}`"))?;
        let before = src[..brace_close].trim_end();
        let after = &src[brace_close..];
        let mut updated = String::with_capacity(src.len() + variant_block.len() + 8);
        updated.push_str(before);
        updated.push('\n');
        updated.push_str(&variant_block);
        updated.push_str(after);
        src = updated;
    } else {
        let reply_enum_name = format!("{target_enum}Reply");
        let enum_snippet = format!(
            "#[export(reply_enum = {reply_enum_name})]\n\
             #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]\n\
             #[serde(tag = \"command\", rename_all = \"camelCase\")]\n\
             pub enum {target_enum} {{\n\
             {variant_block}\
             }}\n\n"
        );
        src = insert_before_contract(&src, &enum_snippet)?;
        src = ensure_contract_list_item(&src, "commands", &target_enum)?;
        src = ensure_contract_list_item(&src, "models", &reply_enum_name)?;
    }

    src = ensure_contract_list_item(&src, "models", reply_ty)?;
    fs::write(lib_rs, src).map_err(|e| format!("failed to write {}: {e}", lib_rs.display()))
}

fn add_rule(lib_rs: &Path, name: &str, rule_type: &str) -> Result<(), String> {
    let mut src = fs::read_to_string(lib_rs)
        .map_err(|e| format!("failed to read {}: {e}", lib_rs.display()))?;
    let rname = name.to_snake_case();
    let snippet = format!(
        "define_rule! {{\n    pub rule {rname}: {rule_type} => [\n        norm(trim),\n        check(string(min = 1, max = 120)),\n    ];\n}}\n\n"
    );
    src = insert_before_contract(&src, &snippet)?;
    fs::write(lib_rs, src).map_err(|e| format!("failed to write {}: {e}", lib_rs.display()))
}

fn add_logic(crate_dir: &Path, name: &str) -> Result<(), String> {
    let lib_rs = crate_dir.join("src/lib.rs");
    let logic_rs = crate_dir.join("src/logic.rs");
    let mut lib_src = fs::read_to_string(&lib_rs)
        .map_err(|e| format!("failed to read {}: {e}", lib_rs.display()))?;
    if !lib_src.contains("mod logic;") {
        let insert_at = lib_src
            .find("define_rule!")
            .or_else(|| lib_src.find("#[export"))
            .or_else(|| lib_src.find("contract!"))
            .unwrap_or(lib_src.len());
        lib_src.insert_str(insert_at, "pub mod logic;\npub use logic::*;\n\n");
        fs::write(&lib_rs, lib_src)
            .map_err(|e| format!("failed to update {}: {e}", lib_rs.display()))?;
    }

    let mut logic_src = if logic_rs.exists() {
        fs::read_to_string(&logic_rs)
            .map_err(|e| format!("failed to read {}: {e}", logic_rs.display()))?
    } else {
        "use pactum::{export, Error};\n".to_string()
    };
    let fn_name = name.to_snake_case();
    if logic_src.contains(&format!("fn {fn_name}(")) {
        return Err(format!("function `{fn_name}` already exists in {}", logic_rs.display()));
    }
    if !logic_src.ends_with('\n') {
        logic_src.push('\n');
    }
    logic_src.push_str(&format!(
        "\n/// Shared pure business logic exported across surfaces (calculations, state transitions, derived views, or validation).\n\
         #[export]\n\
         pub fn {fn_name}(input: &str) -> Result<String, Error> {{\n\
             let trimmed = input.trim();\n\
             if trimmed.is_empty() {{\n\
                 return Err(Error::field_invalid(\"input\", \"EMPTY\", \"input must not be blank\"));\n\
             }}\n\
             Ok(trimmed.to_string())\n\
         }}\n"
    ));
    fs::write(&logic_rs, logic_src)
        .map_err(|e| format!("failed to write {}: {e}", logic_rs.display()))
}

/// `(raw, snake_case)` names from `{name}` / `{*name}` / `:name` path segments (deduplicated, in order).
fn path_placeholders(path: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for seg in path.split('/') {
        let name = if let Some(inner) = seg.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            inner.trim_start_matches('*').trim_end_matches("...")
        } else if let Some(n) = seg.strip_prefix(':') {
            n
        } else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let snake = name.to_snake_case();
        if !out.iter().any(|(_, existing)| *existing == snake) {
            out.push((name.to_string(), snake));
        }
    }
    out
}

/// Path-parameter structs keep the placeholder wire names (no `rename_all`).
fn render_params_struct(name: &str, placeholders: &[(String, String)]) -> String {
    let body = if placeholders.is_empty() {
        "    #[norm(trim)]\n    #[check(string(min = 1, max = 120))]\n    pub value: String,\n".to_string()
    } else {
        placeholders
            .iter()
            .map(|(raw, snake)| {
                if raw == snake {
                    format!("    pub {snake}: String,\n")
                } else {
                    format!("    #[serde(rename = \"{raw}\")]\n    pub {snake}: String,\n")
                }
            })
            .collect::<Vec<_>>()
            .join("")
    };
    format!(
        "#[export]\n\
         #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]\n\
         pub struct {name} {{\n\
         {body}}}\n\n"
    )
}

fn type_exists(src: &str, ident: &str) -> bool {
    src.contains(&format!("struct {ident}")) || src.contains(&format!("enum {ident}"))
}

fn find_command_enum(src: &str) -> Option<String> {
    let idx = src.find("commands:")?;
    let after = &src[idx + "commands:".len()..];
    let open = after.find('[')?;
    let close = after[open..].find(']')?;
    let inner = after[open + 1..open + close].trim();
    inner
        .split(',')
        .map(str::trim)
        .find(|s| !s.is_empty())
        .map(|s| s.rsplit("::").next().unwrap_or(s).to_string())
}

fn render_struct(name: &str, fields: Option<&str>) -> String {
    let parsed_fields = parse_field_list(fields);
    let body = if parsed_fields.is_empty() {
        "    #[norm(trim)]\n    #[check(string(min = 1, max = 120))]\n    pub value: String,\n"
            .to_string()
    } else {
        parsed_fields
            .into_iter()
            .map(|(fname, fty)| format!("    pub {fname}: {fty},\n"))
            .collect::<Vec<_>>()
            .join("")
    };
    format!(
        "#[export]\n\
         #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]\n\
         #[serde(rename_all = \"camelCase\")]\n\
         pub struct {name} {{\n\
         {body}}}\n\n"
    )
}

fn render_command_variant(variant: &str, reply_ty: &str, fields: Option<&str>) -> String {
    let parsed_fields = parse_field_list(fields);
    if parsed_fields.is_empty() {
        format!(
            "    #[reply({reply_ty})]\n\
             {variant},\n"
        )
    } else {
        let body = parsed_fields
            .into_iter()
            .map(|(fname, fty)| format!("        {fname}: {fty},\n"))
            .collect::<Vec<_>>()
            .join("");
        format!(
            "    #[reply({reply_ty})]\n\
             #[serde(rename_all = \"camelCase\")]\n\
             {variant} {{\n\
             {body}\
             }},\n"
        )
    }
}

fn parse_field_list(fields: Option<&str>) -> Vec<(String, String)> {
    let Some(raw) = fields else {
        return Vec::new();
    };
    raw.split(',')
        .filter_map(|item| {
            let (name, ty) = item.trim().split_once(':')?;
            let n = name.trim().to_snake_case();
            let t = ty.trim().to_string();
            if n.is_empty() || t.is_empty() {
                None
            } else {
                Some((n, t))
            }
        })
        .collect()
}

fn insert_before_contract(src: &str, snippet: &str) -> Result<String, String> {
    let pos = src
        .find("contract!")
        .ok_or_else(|| "could not find `contract! { ... }` macro invocation".to_string())?;
    let mut out = String::with_capacity(src.len() + snippet.len());
    out.push_str(&src[..pos]);
    out.push_str(snippet);
    out.push_str(&src[pos..]);
    Ok(out)
}

fn ensure_contract_list_item(src: &str, field: &str, item: &str) -> Result<String, String> {
    let c_pos = src
        .find("contract!")
        .ok_or_else(|| "could not find `contract! { ... }`".to_string())?;
    let open = src[c_pos..]
        .find('{')
        .map(|o| c_pos + o)
        .ok_or_else(|| "malformed `contract!` block".to_string())?;
    let close = find_matching_delim(src, open, '{', '}')
        .ok_or_else(|| "unclosed `contract!` block".to_string())?;

    let block = &src[open..=close];
    let key_pat = format!("{field}:");
    if let Some(k_rel) = block.find(&key_pat) {
        let k_abs = open + k_rel;
        let arr_open = src[k_abs..]
            .find('[')
            .map(|o| k_abs + o)
            .ok_or_else(|| format!("malformed `{field}: [...]` in `contract!`"))?;
        let arr_close = find_matching_delim(src, arr_open, '[', ']')
            .ok_or_else(|| format!("unclosed `{field}: [...]` in `contract!`"))?;
        let inside = &src[arr_open + 1..arr_close];
        if inside
            .split(',')
            .any(|existing| existing.trim() == item)
        {
            return Ok(src.to_string());
        }
        let mut out = String::with_capacity(src.len() + item.len() + 16);
        let before_close = src[..arr_close].trim_end();
        out.push_str(before_close);
        if inside.contains('\n') {
            if !before_close.ends_with('[') && !before_close.ends_with(',') {
                out.push(',');
            }
            out.push_str(&format!("\n        {item},\n    "));
        } else {
            if !before_close.ends_with('[') && !before_close.ends_with(',') {
                out.push_str(", ");
            }
            out.push_str(item);
        }
        out.push_str(&src[arr_close..]);
        Ok(out)
    } else {
        let before_close = src[..close].trim_end();
        let mut out = String::with_capacity(src.len() + field.len() + item.len() + 24);
        out.push_str(before_close);
        out.push_str(&format!("\n    {field}: [\n        {item},\n    ],\n"));
        out.push_str(&src[close..]);
        Ok(out)
    }
}

fn find_matching_delim(s: &str, open_idx: usize, open_ch: char, close_ch: char) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escape = false;
    for (rel, ch) in s[open_idx..].char_indices() {
        if escape {
            escape = false;
            continue;
        }
        if in_str {
            if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        if ch == '"' {
            in_str = true;
            continue;
        }
        if ch == open_ch {
            depth += 1;
        } else if ch == close_ch {
            depth -= 1;
            if depth == 0 {
                return Some(open_idx + rel);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::env;

    use crate::init::{init_project, InitOptions};

    use super::*;

    #[test]
    fn add_model_operation_command_rule_and_logic() {
        let dir = env::temp_dir().join(format!("pactum-add-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        init_project(&InitOptions {
            dir: dir.clone(),
            slug: "shop".into(),
            with_logic: false,
            targets: vec![],
            install_agent_skill: false,
            claude: false,
        })
        .unwrap();

        let lib_rs = dir.join("contract/src/lib.rs");
        add_rule(&lib_rs, "sku", "String").unwrap();
        add_model(&lib_rs, "ItemView", Some("id:String,title:String")).unwrap();
        add_operation(
            &lib_rs,
            "create_item",
            "POST",
            "/api/items",
            Some("CreateItemBody"),
            Some("ItemView"),
            Some(201),
            &OpExtras::default(),
        )
        .unwrap();
        add_command(
            &lib_rs,
            "ReserveStock",
            "ReserveAck",
            Some("ShopCommand"),
            Some("sku:String,qty:u32"),
        )
        .unwrap();
        add_logic(&dir.join("contract"), "check_qty").unwrap();

        let content = fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("pub rule sku: String"));
        assert!(content.contains("pub struct ItemView"));
        assert!(content.contains("pub struct CreateItemBody"));
        assert!(content.contains("create_item(CreateItemBody) -> ItemView @ POST \"/api/items\" = 201"));
        assert!(content.contains("pub enum ShopCommand"));
        assert!(content.contains("ReserveStock {"));
        assert!(content.contains("commands: [\n        ShopCommand,\n    ]"));
        assert!(content.contains("ShopCommandReply"));

        let logic_src = fs::read_to_string(dir.join("contract/src/logic.rs")).unwrap();
        assert!(logic_src.contains("pub fn check_qty("));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_operation_with_params_query_headers_and_errors() {
        let dir = env::temp_dir().join(format!("pactum-add-rich-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        init_project(&InitOptions {
            dir: dir.clone(),
            slug: "shop".into(),
            with_logic: false,
            targets: vec![],
            install_agent_skill: false,
            claude: false,
        })
        .unwrap();

        let lib_rs = dir.join("contract/src/lib.rs");
        add_operation(
            &lib_rs,
            "get_item",
            "GET",
            "/api/orgs/{org_id}/items/{id}",
            None,
            Some("ItemView"),
            None,
            &OpExtras {
                params: Some("ItemParams".into()),
                query: Some("ItemQuery".into()),
                headers: Some("ItemHeaders".into()),
                errors: vec![404, 409],
            },
        )
        .unwrap();

        let content = fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("pub struct ItemParams"));
        assert!(content.contains("pub org_id: String"));
        assert!(content.contains("pub id: String"));
        let params_block = &content[content.find("pub struct ItemParams").unwrap()..];
        let params_block = &params_block[..params_block.find('}').unwrap()];
        assert!(!params_block.contains("camelCase"), "params must keep wire names");
        let before = &content[..content.find("pub struct ItemParams").unwrap()];
        assert!(!before.rsplit("#[export]").next().unwrap().contains("rename_all"));
        assert!(content.contains("pub struct ItemQuery"));
        assert!(content.contains("pub struct ItemHeaders"));
        assert!(content.contains(
            "get_item() -> ItemView @ GET \"/api/orgs/{org_id}/items/{id}\" = 200 params ItemParams query ItemQuery headers ItemHeaders errors [404, 409]"
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_rejects_out_of_range_error_statuses() {
        let args = AddArgs {
            kind: AddKind::Operation,
            name: "get_item".into(),
            dir: env::temp_dir().join("pactum-add-bad-errors"),
            crate_name: None,
            fields: None,
            method: None,
            path: Some("/x".into()),
            body: None,
            response: None,
            status: None,
            params: None,
            query: None,
            headers: None,
            errors: vec![200],
            reply: None,
            cmd_enum: None,
            rule_type: "String".into(),
        };
        let err = run_add_args(args).unwrap_err();
        assert!(err.contains("400..=599"), "got: {err}");
    }

    #[test]
    fn path_placeholders_cover_brace_colon_wildcards_and_dedupe() {
        assert_eq!(
            path_placeholders("/a/{orgId}/b/:item_id/{*rest}/{org_id}"),
            vec![
                ("orgId".to_string(), "org_id".to_string()),
                ("item_id".to_string(), "item_id".to_string()),
                ("rest".to_string(), "rest".to_string()),
            ]
        );
        let rendered = render_params_struct("P", &path_placeholders("/x/{orgId}/{id}"));
        assert!(rendered.contains("#[serde(rename = \"orgId\")]\n    pub org_id: String"));
        assert!(rendered.contains("pub id: String"));
        assert!(!rendered.contains("rename_all"));
    }

    #[test]
    fn add_operation_deduplicates_error_statuses() {
        let dir = env::temp_dir().join(format!("pactum-add-dedupe-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        init_project(&InitOptions {
            dir: dir.clone(),
            slug: "shop".into(),
            with_logic: false,
            targets: vec![],
            install_agent_skill: false,
            claude: false,
        })
        .unwrap();
        let lib_rs = dir.join("contract/src/lib.rs");
        add_operation(
            &lib_rs,
            "get_item",
            "GET",
            "/items",
            None,
            Some("ItemView"),
            None,
            &OpExtras {
                errors: vec![404, 404, 409],
                ..OpExtras::default()
            },
        )
        .unwrap();
        let content = fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("errors [404, 409]"), "{content}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_rejects_operation_only_flags_on_other_kinds() {
        let args = AddArgs {
            kind: AddKind::Model,
            name: "Item".into(),
            dir: env::temp_dir().join("pactum-add-bad-kind-flags"),
            crate_name: None,
            fields: None,
            method: Some("POST".into()),
            path: Some("/items".into()),
            body: None,
            response: None,
            status: Some(201),
            params: Some("ItemParams".into()),
            query: None,
            headers: None,
            errors: vec![404],
            reply: None,
            cmd_enum: None,
            rule_type: "String".into(),
        };
        let err = run_add_args(args).unwrap_err();
        assert!(err.contains("--method"), "got: {err}");
        assert!(err.contains("--path"), "got: {err}");
        assert!(err.contains("--status"), "got: {err}");
        assert!(err.contains("--params"), "got: {err}");
        assert!(err.contains("--errors"), "got: {err}");
        assert!(err.contains("add model"), "got: {err}");
    }
}
