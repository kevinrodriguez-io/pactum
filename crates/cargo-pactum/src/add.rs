use std::fs;
use std::path::{Path, PathBuf};

use heck::{ToSnakeCase, ToUpperCamelCase};

use crate::check::{discover_pactum_crates, find_crate_dir, is_contract_crate_name};

pub fn run_add(args: &[String]) -> Result<i32, String> {
    if args.is_empty() || args.first().is_some_and(|a| a == "-h" || a == "--help") {
        print_add_help();
        return Ok(0);
    }

    let kind = args[0].as_str();
    let Some(name) = args.get(1) else {
        return Err(format!("missing name for `cargo pactum add {kind} <name>`"));
    };
    if name.starts_with('-') {
        return Err(format!("expected item name after `{kind}`, found `{name}`"));
    }

    let mut dir = PathBuf::from(".");
    let mut pkg_override: Option<String> = None;
    let mut fields: Option<String> = None;
    let mut method: Option<String> = None;
    let mut path: Option<String> = None;
    let mut body: Option<String> = None;
    let mut response: Option<String> = None;
    let mut status: Option<u16> = None;
    let mut reply: Option<String> = None;
    let mut cmd_enum: Option<String> = None;
    let mut rule_type = "String".to_string();

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                i += 1;
                dir = PathBuf::from(args.get(i).ok_or("--dir requires a path")?);
            }
            "-p" | "--crate" => {
                i += 1;
                pkg_override = Some(args.get(i).ok_or("--crate requires a crate name")?.clone());
            }
            "--fields" => {
                i += 1;
                fields = Some(args.get(i).ok_or("--fields requires field:Type,...")?.clone());
            }
            "--method" => {
                i += 1;
                method = Some(args.get(i).ok_or("--method requires GET|POST|PUT|PATCH|DELETE")?.clone());
            }
            "--path" => {
                i += 1;
                path = Some(args.get(i).ok_or("--path requires a route string")?.clone());
            }
            "--body" => {
                i += 1;
                body = Some(args.get(i).ok_or("--body requires a struct name")?.clone());
            }
            "--response" => {
                i += 1;
                response = Some(args.get(i).ok_or("--response requires a view type name")?.clone());
            }
            "--status" => {
                i += 1;
                let s = args.get(i).ok_or("--status requires an HTTP status code")?;
                status = Some(s.parse::<u16>().map_err(|_| format!("invalid status code `{s}`"))?);
            }
            "--reply" => {
                i += 1;
                reply = Some(args.get(i).ok_or("--reply requires a reply type name")?.clone());
            }
            "--enum" => {
                i += 1;
                cmd_enum = Some(args.get(i).ok_or("--enum requires a command enum name")?.clone());
            }
            "--type" => {
                i += 1;
                rule_type = args.get(i).ok_or("--type requires a Rust type")?.clone();
            }
            "-h" | "--help" => {
                print_add_help();
                return Ok(0);
            }
            other => return Err(format!("unknown flag `{other}`")),
        }
        i += 1;
    }

    let crate_dir = resolve_contract_dir(&dir, pkg_override.as_deref())?;
    let lib_rs = crate_dir.join("src/lib.rs");
    if !lib_rs.exists() {
        return Err(format!("missing {}", lib_rs.display()));
    }

    match kind {
        "model" => add_model(&lib_rs, name, fields.as_deref())?,
        "operation" => add_operation(
            &lib_rs,
            name,
            method.as_deref().unwrap_or("GET"),
            path.as_deref()
                .ok_or("`add operation` requires `--path \"/...\"`")?,
            body.as_deref(),
            response.as_deref(),
            status,
        )?,
        "command" => add_command(
            &lib_rs,
            name,
            reply
                .as_deref()
                .ok_or("`add command` requires `--reply <ReplyType>`")?,
            cmd_enum.as_deref(),
            fields.as_deref(),
        )?,
        "rule" => add_rule(&lib_rs, name, &rule_type)?,
        "logic" => add_logic(&crate_dir, name)?,
        other => {
            return Err(format!(
                "unknown item kind `{other}` (expected model, operation, command, rule, or logic)"
            ))
        }
    }

    println!("updated {} ({kind} `{name}`)", lib_rs.display());
    Ok(0)
}

fn print_add_help() {
    println!(
        "Usage: cargo pactum add <kind> <name> [options]\n\
         \n\
         Kinds:\n\
         \tmodel <Name> [--fields \"title:String,count:u32\"]\n\
         \toperation <op_name> --method <METHOD> --path <\"/path\"> [--body <Body>] [--response <View>] [--status <code>]\n\
         \tcommand <VariantName> --reply <ReplyType> [--enum <CmdEnum>] [--fields \"field:Type,...\"]\n\
         \trule <rule_name> [--type <Type>]\n\
         \tlogic <fn_name>   (shared pure business logic #[export] fn)"
    );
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

fn add_operation(
    lib_rs: &Path,
    name: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
    response: Option<&str>,
    status: Option<u16>,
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

    let op_entry = match body {
        Some(b) => format!("{op_name}({b}) -> {resp_name} @ {method_upper} \"{path}\" = {status_code}"),
        None => format!("{op_name}() -> {resp_name} @ {method_upper} \"{path}\" = {status_code}"),
    };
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
}
