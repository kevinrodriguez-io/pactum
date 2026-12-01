use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use pactum_annotations::{CommandSpec, FieldSchema, ModelKind, ModelSchema, VariantSchema};

use crate::catalog::{ContractCatalog, OperationSpec};
use crate::error::Error;
use crate::path::{parse_path_template, PathSegment};

/// Configuration options for TypeScript declaration rendering.
#[derive(Debug, Clone, Default)]
pub struct TypeScriptOptions {
    /// Custom file header replacing the default generated comment banner.
    pub header: Option<String>,
    /// Per-model TypeScript type overrides keyed by `ModelSchema::name`.
    pub model_overrides: BTreeMap<String, String>,
}

/// Configuration options for transport-agnostic typed TypeScript HTTP & WebSocket client rendering.
#[derive(Debug, Clone, Default)]
pub struct TypeScriptClientOptions {
    /// Underlying type declaration options (used for the banner and when `types_import` is `None`).
    pub ts: TypeScriptOptions,
    /// Optional module specifier (e.g. `"./types"`) to `import type { ... }` from instead of
    /// inlining all contract type declarations into the client file.
    pub types_import: Option<String>,
}

/// Render a standalone `.d.ts` contract module describing every model, command, event, and operation.
pub fn render_typescript(catalog: &ContractCatalog) -> Result<String, Error> {
    render_typescript_with(catalog, &TypeScriptOptions::default())
}

/// Render a `.d.ts` contract module with custom header and model overrides.
pub fn render_typescript_with(
    catalog: &ContractCatalog,
    opts: &TypeScriptOptions,
) -> Result<String, Error> {
    let mut out = String::new();
    write_banner(&mut out, catalog, opts.header.as_deref());

    let existing_names: BTreeSet<&str> = catalog.models.iter().map(|m| m.name.as_str()).collect();
    let mut has_command_enum = false;

    for model in &catalog.models {
        write_jsdoc(&mut out, "", model.doc.as_deref(), model.deprecated);
        if let Some(override_ty) = opts
            .model_overrides
            .get(&model.name)
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                model
                    .ts_type
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
        {
            writeln!(out, "export type {} = {override_ty};\n", model.name).expect("write override");
            if model.kind == ModelKind::CommandEnum {
                has_command_enum = true;
                emit_command_companions(&mut out, model, &existing_names, true);
            }
            continue;
        }

        match model.kind {
            ModelKind::Struct => render_struct_model(&mut out, model),
            ModelKind::Newtype => {
                let inner = model
                    .fields
                    .first()
                    .map(field_ts_type)
                    .unwrap_or_else(|| "unknown".to_string());
                writeln!(out, "export type {} = {inner};\n", model.name).expect("write newtype");
            }
            ModelKind::CommandEnum => {
                has_command_enum = true;
                render_command_enum(&mut out, model, &existing_names);
            }
            ModelKind::Enum => render_enum_model(&mut out, model, &existing_names),
        }
    }

    if !has_command_enum && !catalog.commands.is_empty() {
        let synthetic = ModelSchema {
            name: "ContractCommand".to_string(),
            kind: ModelKind::CommandEnum,
            tag: Some("command".to_string()),
            content: None,
            untagged: false,
            ts_type: None,
            doc: None,
            deprecated: false,
            fields: Vec::new(),
            invariants: Vec::new(),
            variants: Vec::new(),
            commands: catalog.commands.clone(),
        };
        if !existing_names.contains("ContractCommand") {
            render_command_enum(&mut out, &synthetic, &existing_names);
        }
    }

    if !catalog.operations.is_empty() {
        render_operations(&mut out, &catalog.operations, &existing_names);
    }

    while out.ends_with("\n\n") {
        out.pop();
    }

    Ok(out)
}

fn render_struct_model(out: &mut String, model: &ModelSchema) {
    let own = own_fields(&model.fields);
    let flat = flat_types(&model.fields);
    if own.is_empty() && flat.is_empty() {
        writeln!(out, "export type {} = Record<string, never>;\n", model.name)
            .expect("write empty struct");
        return;
    }
    if flat.is_empty() {
        writeln!(out, "export type {} = {{", model.name).expect("write struct start");
        render_fields(out, &own, "  ");
        out.push_str("};\n\n");
        return;
    }
    if own.is_empty() {
        writeln!(out, "export type {} = {};\n", model.name, flat.join(" & "))
            .expect("write flattened struct");
        return;
    }
    writeln!(out, "export type {} = {{", model.name).expect("write struct start");
    render_fields(out, &own, "  ");
    writeln!(out, "}} & {};\n", flat.join(" & ")).expect("write flattened struct tail");
}

fn render_command_enum(out: &mut String, model: &ModelSchema, existing_names: &BTreeSet<&str>) {
    let tag = model.tag.as_deref().unwrap_or("command");
    let tag_key = format_ts_key(tag);
    if model.commands.is_empty() {
        writeln!(out, "export type {} = never;\n", model.name).expect("write empty commands");
    } else {
        writeln!(out, "export type {} =", model.name).expect("write command enum start");
        for cmd in &model.commands {
            let cmd_lit = json_literal(&cmd.name);
            write_jsdoc(out, "  ", cmd.doc.as_deref(), cmd.deprecated);
            if model.untagged {
                if cmd.fields.is_empty() {
                    writeln!(out, "  | null").expect("write untagged unit command");
                } else {
                    writeln!(out, "  | {{").expect("write untagged command header");
                    render_fields(out, &own_fields(&cmd.fields), "      ");
                    out.push_str(&format!("    }}{}\n", flat_suffix(&cmd.fields)));
                }
            } else if let Some(content_key) = model.content.as_deref() {
                let content_prop = format_ts_key(content_key);
                if cmd.fields.is_empty() {
                    writeln!(out, "  | {{ {tag_key}: {cmd_lit} }}")
                        .expect("write adj unit command");
                } else {
                    writeln!(
                        out,
                        "  | {{\n      {tag_key}: {cmd_lit};\n      {content_prop}: {{"
                    )
                    .expect("write adj command header");
                    render_fields(out, &own_fields(&cmd.fields), "        ");
                    out.push_str(&format!("      }}{};\n    }}\n", flat_suffix(&cmd.fields)));
                }
            } else if cmd.fields.is_empty() {
                writeln!(out, "  | {{ {tag_key}: {cmd_lit} }}").expect("write unit command");
            } else {
                writeln!(out, "  | {{\n      {tag_key}: {cmd_lit};").expect("write command header");
                render_fields(out, &own_fields(&cmd.fields), "      ");
                out.push_str(&format!("    }}{}\n", flat_suffix(&cmd.fields)));
            }
        }
        out.push_str(";\n\n");
    }

    emit_command_companions(out, model, existing_names, model.untagged);
}

fn emit_command_companions(
    out: &mut String,
    model: &ModelSchema,
    existing_names: &BTreeSet<&str>,
    use_literal_names: bool,
) {
    let tag = model.tag.as_deref().unwrap_or("command");
    let name_alias = format!("{}Name", model.name);
    if !existing_names.contains(name_alias.as_str()) {
        if use_literal_names {
            if model.commands.is_empty() {
                writeln!(out, "export type {name_alias} = never;\n")
                    .expect("write empty command name alias");
            } else {
                let union: Vec<String> = model
                    .commands
                    .iter()
                    .map(|cmd| json_literal(&cmd.name))
                    .collect();
                writeln!(out, "export type {name_alias} = {};\n", union.join(" | "))
                    .expect("write literal command name alias");
            }
        } else {
            let tag_lit = json_literal(tag);
            writeln!(out, "export type {name_alias} = {}[{tag_lit}];\n", model.name)
                .expect("write command name alias");
        }
    }

    let reply_map_alias = format!("{}ReplyMap", model.name);
    if !existing_names.contains(reply_map_alias.as_str()) {
        if model.commands.is_empty() {
            writeln!(out, "export type {reply_map_alias} = Record<string, never>;\n")
                .expect("write empty reply map");
        } else {
            writeln!(out, "export type {reply_map_alias} = {{")
                .expect("write reply map start");
            for cmd in &model.commands {
                let cmd_lit = json_literal(&cmd.name);
                let reply_ty = rust_type_to_ts(&cmd.reply);
                write_jsdoc(out, "  ", cmd.doc.as_deref(), cmd.deprecated);
                writeln!(out, "  {cmd_lit}: {reply_ty};").expect("write reply entry");
            }
            out.push_str("};\n\n");
        }
    }
}

fn render_enum_model(out: &mut String, model: &ModelSchema, existing_names: &BTreeSet<&str>) {
    if model.variants.is_empty() {
        writeln!(out, "export type {} = never;\n", model.name).expect("write empty enum");
        return;
    }

    writeln!(out, "export type {} =", model.name).expect("write enum start");
    for variant in &model.variants {
        render_enum_variant(
            out,
            variant,
            model.tag.as_deref(),
            model.content.as_deref(),
            model.untagged,
        );
    }
    out.push_str(";\n\n");

    if !model.untagged {
        emit_enum_tag_alias(out, model, existing_names);
    }
}

fn emit_enum_tag_alias(out: &mut String, model: &ModelSchema, existing_names: &BTreeSet<&str>) {
    let Some(tag_key) = model.tag.as_deref() else {
        return;
    };
    let alias = if tag_key == "type" {
        format!("{}Type", model.name)
    } else {
        format!("{}Tag", model.name)
    };
    if !existing_names.contains(alias.as_str()) {
        let tag_lit = json_literal(tag_key);
        writeln!(out, "export type {alias} = {}[{tag_lit}];\n", model.name)
            .expect("write enum tag alias");
    }
}

fn render_enum_variant(
    out: &mut String,
    v: &VariantSchema,
    tag: Option<&str>,
    content: Option<&str>,
    untagged: bool,
) {
    let vname_lit = json_literal(&v.name);
    write_jsdoc(out, "  ", v.doc.as_deref(), v.deprecated);
    if untagged {
        let payload = variant_payload_inline(v);
        writeln!(out, "  | {payload}").expect("write untagged variant");
        return;
    }

    if let (Some(tag_key), Some(content_key)) = (tag, content) {
        let tag_prop = format_ts_key(tag_key);
        let content_prop = format_ts_key(content_key);
        if v.fields.is_empty() {
            writeln!(out, "  | {{ {tag_prop}: {vname_lit} }}").expect("write adj unit variant");
        } else if v.tuple {
            let payload = tuple_payload_ts(&v.fields);
            writeln!(
                out,
                "  | {{ {tag_prop}: {vname_lit}; {content_prop}: {payload} }}"
            )
            .expect("write adj tuple variant");
        } else {
            writeln!(
                out,
                "  | {{\n      {tag_prop}: {vname_lit};\n      {content_prop}: {{"
            )
            .expect("write adj struct variant start");
            render_fields(out, &own_fields(&v.fields), "        ");
            out.push_str(&format!("      }}{};\n    }}\n", flat_suffix(&v.fields)));
        }
        return;
    }

    if let Some(tag_key) = tag {
        let tag_prop = format_ts_key(tag_key);
        if v.fields.is_empty() {
            writeln!(out, "  | {{ {tag_prop}: {vname_lit} }}").expect("write tagged unit variant");
        } else if v.tuple {
            let payload = tuple_payload_ts(&v.fields);
            let wrapped = wrap_for_intersection(&payload);
            writeln!(out, "  | ({{ {tag_prop}: {vname_lit} }} & {wrapped})")
                .expect("write tagged tuple variant");
        } else {
            writeln!(out, "  | {{\n      {tag_prop}: {vname_lit};")
                .expect("write tagged struct variant start");
            render_fields(out, &own_fields(&v.fields), "      ");
            out.push_str(&format!("    }}{}\n", flat_suffix(&v.fields)));
        }
        return;
    }

    // Externally tagged serde default.
    let vprop = format_ts_key(&v.name);
    if v.fields.is_empty() {
        writeln!(out, "  | {vname_lit}").expect("write external unit variant");
    } else if v.tuple {
        let payload = tuple_payload_ts(&v.fields);
        writeln!(out, "  | {{ {vprop}: {payload} }}").expect("write external tuple variant");
    } else {
        writeln!(out, "  | {{\n      {vprop}: {{").expect("write external struct variant start");
        render_fields(out, &own_fields(&v.fields), "        ");
        out.push_str(&format!("      }}{};\n    }}\n", flat_suffix(&v.fields)));
    }
}

fn variant_payload_inline(v: &VariantSchema) -> String {
    if v.fields.is_empty() {
        "null".to_string()
    } else if v.tuple {
        tuple_payload_ts(&v.fields)
    } else {
        let mut s = String::from("{\n");
        render_fields(&mut s, &own_fields(&v.fields), "      ");
        s.push_str(&format!("    }}{}", flat_suffix(&v.fields)));
        s
    }
}

fn field_ts_type(field: &FieldSchema) -> String {
    if let Some(custom) = field
        .ts_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        custom.to_string()
    } else {
        rust_type_to_ts(&field.type_name)
    }
}

fn tuple_payload_ts(fields: &[FieldSchema]) -> String {
    if fields.len() == 1 {
        field_ts_type(&fields[0])
    } else {
        let parts: Vec<String> = fields.iter().map(field_ts_type).collect();
        format!("[{}]", parts.join(", "))
    }
}

fn wrap_for_intersection(ty: &str) -> String {
    if ty.contains('|') {
        format!("({ty})")
    } else {
        ty.to_string()
    }
}

fn render_operations(
    out: &mut String,
    operations: &[OperationSpec],
    existing_names: &BTreeSet<&str>,
) {
    if !existing_names.contains("ContractOperations") {
        writeln!(out, "export type ContractOperations = {{").expect("write ops start");
        for op in operations {
            let key = format_ts_key(&op.name);
            write_jsdoc(out, "  ", op.doc.as_deref(), op.deprecated);
            writeln!(out, "  {key}: {{").expect("write op entry start");
            if let Some(method) = &op.method {
                let m_lit = json_literal(&method.to_ascii_uppercase());
                writeln!(out, "    method: {m_lit};").expect("write op method");
            }
            if let Some(path) = &op.path {
                let p_lit = json_literal(path);
                writeln!(out, "    path: {p_lit};").expect("write op path");
            }
            if let Some(status) = op.status {
                writeln!(out, "    status: {status};").expect("write op status");
            }
            let body_ty = op
                .body
                .as_deref()
                .map(rust_type_to_ts)
                .unwrap_or_else(|| "null".to_string());
            let resp_ty = rust_type_to_ts(&op.response);
            writeln!(out, "    body: {body_ty};").expect("write op body");
            writeln!(out, "    response: {resp_ty};").expect("write op response");
            if let Some(params_ty) = op.path_params.as_deref() {
                let ts = rust_type_to_ts(params_ty);
                writeln!(out, "    params: {ts};").expect("write op params");
            }
            if let Some(query_ty) = op.query.as_deref() {
                let ts = rust_type_to_ts(query_ty);
                writeln!(out, "    query: {ts};").expect("write op query");
            }
            if let Some(headers_ty) = op.headers.as_deref() {
                let ts = rust_type_to_ts(headers_ty);
                writeln!(out, "    headers: {ts};").expect("write op headers");
            }
            if !op.errors.is_empty() {
                let codes: BTreeSet<u16> = op.errors.iter().copied().collect();
                let union = codes
                    .into_iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" | ");
                writeln!(out, "    errors: {union};").expect("write op errors");
            }
            out.push_str("  };\n");
        }
        out.push_str("};\n\n");
    }

    if !existing_names.contains("ContractOperationName") {
        out.push_str("export type ContractOperationName = keyof ContractOperations;\n\n");
    }

    let endpoints: Vec<&OperationSpec> = operations
        .iter()
        .filter(|op| op.method.is_some() && op.path.is_some())
        .collect();
    if !endpoints.is_empty() && !existing_names.contains("ContractEndpointName") {
        let union: Vec<String> = endpoints.iter().map(|op| json_literal(&op.name)).collect();
        writeln!(
            out,
            "export type ContractEndpointName = {};\n",
            union.join(" | ")
        )
        .expect("write endpoint names");
    }
}

fn own_fields(fields: &[FieldSchema]) -> Vec<FieldSchema> {
    fields.iter().filter(|f| !f.flatten).cloned().collect()
}

/// TypeScript types of `#[serde(flatten)]` fields (`Partial<T>` when optional, parenthesised unions).
fn flat_types(fields: &[FieldSchema]) -> Vec<String> {
    fields
        .iter()
        .filter(|f| f.flatten)
        .map(|f| {
            let ty = field_ts_type(f);
            if f.optional {
                let inner = ty.strip_suffix(" | null").unwrap_or(&ty);
                format!("Partial<{inner}>")
            } else {
                wrap_for_intersection(&ty)
            }
        })
        .collect()
}

fn flat_suffix(fields: &[FieldSchema]) -> String {
    let flat = flat_types(fields);
    if flat.is_empty() {
        String::new()
    } else {
        format!(" & {}", flat.join(" & "))
    }
}

fn write_jsdoc(out: &mut String, indent: &str, doc: Option<&str>, deprecated: bool) {
    if doc.is_none() && !deprecated {
        return;
    }
    let escaped = doc.map(|d| d.replace("*/", "*\\/"));
    match (escaped.as_deref(), deprecated) {
        (Some(d), false) if !d.contains('\n') => {
            writeln!(out, "{indent}/** {d} */").expect("write jsdoc");
        }
        _ => {
            writeln!(out, "{indent}/**").expect("write jsdoc start");
            if let Some(d) = escaped.as_deref() {
                for line in d.lines() {
                    if line.is_empty() {
                        writeln!(out, "{indent} *").expect("write jsdoc blank");
                    } else {
                        writeln!(out, "{indent} * {line}").expect("write jsdoc line");
                    }
                }
            }
            if deprecated {
                writeln!(out, "{indent} * @deprecated").expect("write jsdoc deprecated");
            }
            writeln!(out, "{indent} */").expect("write jsdoc end");
        }
    }
}

fn render_fields(out: &mut String, fields: &[FieldSchema], indent: &str) {
    for field in fields {
        let key = format_ts_key(&field.name);
        let ts_ty = field_ts_type(field);
        let opt = if field.optional { "?" } else { "" };
        write_jsdoc(out, indent, field.doc.as_deref(), field.deprecated);
        writeln!(out, "{indent}{key}{opt}: {ts_ty};").expect("write field");
    }
}

/// Map a Rust type path string from `FieldSchema::type_name` to TypeScript syntax.
pub fn rust_type_to_ts(raw: &str) -> String {
    let ty = raw.trim();
    if ty == "()" {
        return "null".to_string();
    }

    if let Some(inner) =
        strip_generic_wrapper(ty, &["Option", "core::option::Option", "std::option::Option"])
    {
        let inner_ts = rust_type_to_ts(inner);
        return if inner_ts.ends_with(" | null") || inner_ts == "null" {
            inner_ts
        } else {
            format!("{inner_ts} | null")
        };
    }

    if let Some(inner) = strip_generic_wrapper(
        ty,
        &[
            "Box",
            "std::boxed::Box",
            "alloc::boxed::Box",
            "Arc",
            "std::sync::Arc",
            "alloc::sync::Arc",
            "Rc",
            "std::rc::Rc",
            "alloc::rc::Rc",
        ],
    ) {
        return rust_type_to_ts(inner);
    }

    if let Some(inner) =
        strip_generic_wrapper(ty, &["Cow", "std::borrow::Cow", "alloc::borrow::Cow"])
    {
        if let Some(value_ty) = split_top_level_all(inner, ',')
            .into_iter()
            .rfind(|p| !p.is_empty() && !p.starts_with('\''))
        {
            return rust_type_to_ts(value_ty);
        }
    }

    if let Some(inner) = strip_generic_wrapper(
        ty,
        &[
            "Vec",
            "std::vec::Vec",
            "alloc::vec::Vec",
            "VecDeque",
            "std::collections::VecDeque",
            "alloc::collections::VecDeque",
            "HashSet",
            "std::collections::HashSet",
            "BTreeSet",
            "std::collections::BTreeSet",
            "alloc::collections::BTreeSet",
            "IndexSet",
            "indexmap::IndexSet",
        ],
    ) {
        if let Some(elem_ty) = split_top_level_all(inner, ',')
            .into_iter()
            .find(|p| !p.is_empty())
        {
            let inner_ts = rust_type_to_ts(elem_ty);
            return format_ts_array(&inner_ts);
        }
    }

    if let Some(inner) = strip_generic_wrapper(
        ty,
        &[
            "BTreeMap",
            "std::collections::BTreeMap",
            "alloc::collections::BTreeMap",
            "HashMap",
            "std::collections::HashMap",
            "IndexMap",
            "indexmap::IndexMap",
        ],
    ) {
        let parts = split_top_level_all(inner, ',');
        if parts.len() >= 2 {
            let k_ts = rust_type_to_ts(parts[0]);
            let v_ts = rust_type_to_ts(parts[1]);
            return format!("Record<{k_ts}, {v_ts}>");
        }
    }

    if let Some(inner) = ty.strip_prefix("&[").and_then(|s| s.strip_suffix(']')) {
        return format_ts_array(&rust_type_to_ts(inner));
    }

    if ty.starts_with('[') && ty.ends_with(']') {
        let inner = ty[1..ty.len() - 1].trim();
        if let Some((elem_raw, len_raw)) = split_top_level_once(inner, ';') {
            let elem_ts = rust_type_to_ts(elem_raw);
            if let Ok(len) = len_raw.trim().parse::<usize>() {
                if len <= 16 {
                    return format!("[{}]", vec![elem_ts; len].join(", "));
                }
            }
            return format_ts_array(&elem_ts);
        }
        return format_ts_array(&rust_type_to_ts(inner));
    }

    if ty.starts_with('(') && ty.ends_with(')') {
        let inner = ty[1..ty.len() - 1].trim();
        if inner.is_empty() {
            return "null".to_string();
        }
        let parts = split_top_level_all(inner, ',');
        let rendered: Vec<String> = parts
            .into_iter()
            .filter(|p| !p.is_empty())
            .map(rust_type_to_ts)
            .collect();
        return format!("[{}]", rendered.join(", "));
    }

    match ty {
        "String" | "str" | "&str" | "char" | "std::string::String" | "alloc::string::String" => {
            "string".to_string()
        }
        "bool" => "boolean".to_string(),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
        | "u128" | "usize" | "f32" | "f64" => "number".to_string(),
        "Value" | "serde_json::Value" => "unknown".to_string(),
        other => {
            if let Some(open) = other.find('<') {
                if other.ends_with('>') {
                    let head = other[..open].trim();
                    let short_head = head.rsplit("::").next().unwrap_or(head).trim();
                    let args_raw = other[open + 1..other.len() - 1].trim();
                    let rendered: Vec<String> = split_top_level_all(args_raw, ',')
                        .into_iter()
                        .filter(|p| !p.is_empty() && !p.starts_with('\''))
                        .map(rust_type_to_ts)
                        .collect();
                    return if rendered.is_empty() {
                        short_head.to_string()
                    } else {
                        format!("{short_head}<{}>", rendered.join(", "))
                    };
                }
            }
            other.rsplit("::").next().unwrap_or(other).trim().to_string()
        }
    }
}

fn format_ts_array(inner: &str) -> String {
    if inner.contains('|') || inner.contains('&') || inner.contains(' ') {
        format!("Array<{inner}>")
    } else {
        format!("{inner}[]")
    }
}

fn strip_generic_wrapper<'a>(ty: &'a str, names: &[&str]) -> Option<&'a str> {
    let open = ty.find('<')?;
    if !ty.ends_with('>') {
        return None;
    }
    let head = ty[..open].trim().trim_start_matches("::");
    if names.contains(&head) {
        Some(ty[open + 1..ty.len() - 1].trim())
    } else {
        None
    }
}

fn split_top_level_once(input: &str, delim: char) -> Option<(&str, &str)> {
    let mut depth_angle = 0usize;
    let mut depth_paren = 0usize;
    let mut depth_bracket = 0usize;
    for (idx, ch) in input.char_indices() {
        match ch {
            '<' => depth_angle += 1,
            '>' => depth_angle = depth_angle.saturating_sub(1),
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => depth_bracket += 1,
            ']' => depth_bracket = depth_bracket.saturating_sub(1),
            c if c == delim && depth_angle == 0 && depth_paren == 0 && depth_bracket == 0 => {
                return Some((input[..idx].trim(), input[idx + ch.len_utf8()..].trim()));
            }
            _ => {}
        }
    }
    None
}

fn split_top_level_all(input: &str, delim: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = input;
    while let Some((head, tail)) = split_top_level_once(rest, delim) {
        parts.push(head);
        rest = tail;
    }
    parts.push(rest.trim());
    parts
}

fn is_valid_ts_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
}

fn format_ts_key(key: &str) -> String {
    if is_valid_ts_ident(key) {
        key.to_string()
    } else {
        json_literal(key)
    }
}

fn json_literal(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s.replace('"', "\\\"")))
}

/// Render a zero-dependency, transport-agnostic typed TypeScript client for routed HTTP operations
/// and/or WebSocket commands and events in `catalog`, inlining all contract type declarations.
pub fn render_typescript_client(catalog: &ContractCatalog) -> Result<String, Error> {
    render_typescript_client_with(catalog, &TypeScriptClientOptions::default())
}

const RESERVED_SHARED_CLIENT_EXPORTS: &[&str] = &["PactumFieldIssue", "PactumErrorBody"];

const RESERVED_HTTP_CLIENT_EXPORTS: &[&str] = &[
    "PactumFetch",
    "PactumRequestOptions",
    "PactumFetchOptions",
    "PactumRequest",
    "PactumTransport",
    "PactumClientOptions",
    "PactumHttpError",
    "CONTRACT_ROUTES",
    "ContractClient",
    "createFetchTransport",
    "createClient",
];

const RESERVED_WS_CLIENT_EXPORTS: &[&str] = &[
    "PactumClientEnvelope",
    "PactumServerEnvelope",
    "PactumWsError",
    "PactumWsWirePayload",
    "PactumWsSocketLike",
    "PactumWsSendOptions",
    "PactumWsTransport",
    "PactumWebSocketOptions",
    "PactumWsClientOptions",
    "ContractWsClient",
    "createWebSocketTransport",
    "createWsClient",
];

const RESERVED_WS_CLIENT_METHODS: &[&str] = &["send", "onEvent", "onError", "onClose", "close"];

struct WsCommandEntry<'a> {
    cmd: &'a CommandSpec,
    tag: &'a str,
    content: Option<&'a str>,
    untagged: bool,
}

/// Render a zero-dependency, transport-agnostic typed TypeScript client covering routed HTTP
/// operations (`PactumTransport` + default `createFetchTransport` + `createClient`) and/or
/// WebSocket commands & events (`PactumWsTransport` + default `createWebSocketTransport` +
/// `createWsClient`), with optional `types_import` to import contract types from a separate module.
pub fn render_typescript_client_with(
    catalog: &ContractCatalog,
    opts: &TypeScriptClientOptions,
) -> Result<String, Error> {
    let existing_names: BTreeSet<&str> = catalog.models.iter().map(|m| m.name.as_str()).collect();
    let model_map: BTreeMap<&str, &ModelSchema> =
        catalog.models.iter().map(|m| (m.name.as_str(), m)).collect();

    let routed_ops: Vec<&OperationSpec> = catalog
        .operations
        .iter()
        .filter(|op| op.method.is_some() && op.path.is_some())
        .collect();

    let cmd_models: Vec<&ModelSchema> = catalog
        .models
        .iter()
        .filter(|m| m.kind == ModelKind::CommandEnum)
        .collect();
    let synthetic_cmd_model: Option<ModelSchema> =
        if cmd_models.is_empty() && !catalog.commands.is_empty() {
            if existing_names.contains("ContractCommand") {
                return Err(Error::invalid(
                    "TYPESCRIPT_CLIENT_COLLISION",
                    "model `ContractCommand` collides with synthesized WebSocket command union `ContractCommand`",
                ));
            }
            Some(ModelSchema {
                name: "ContractCommand".to_string(),
                kind: ModelKind::CommandEnum,
                tag: Some("command".to_string()),
                content: None,
                untagged: false,
                ts_type: None,
                doc: None,
                deprecated: false,
                fields: Vec::new(),
                invariants: Vec::new(),
                variants: Vec::new(),
                commands: catalog.commands.clone(),
            })
        } else {
            None
        };

    let mut ws_command_enum_names: Vec<&str> = Vec::new();
    let mut ws_commands: Vec<WsCommandEntry<'_>> = Vec::new();
    for m in &cmd_models {
        ws_command_enum_names.push(m.name.as_str());
        let tag = m.tag.as_deref().unwrap_or("command");
        for cmd in &m.commands {
            ws_commands.push(WsCommandEntry {
                cmd,
                tag,
                content: m.content.as_deref(),
                untagged: m.untagged,
            });
        }
    }
    if let Some(ref synth) = synthetic_cmd_model {
        ws_command_enum_names.push(synth.name.as_str());
        let tag = synth.tag.as_deref().unwrap_or("command");
        for cmd in &synth.commands {
            ws_commands.push(WsCommandEntry {
                cmd,
                tag,
                content: synth.content.as_deref(),
                untagged: synth.untagged,
            });
        }
    }

    let event_name_set: BTreeSet<&str> = catalog.events.iter().map(String::as_str).collect();
    let (ws_event_enum_names, has_uncovered_events) = if event_name_set.is_empty() {
        (Vec::new(), false)
    } else {
        let candidates: Vec<&ModelSchema> = catalog
            .models
            .iter()
            .filter(|m| {
                m.kind == ModelKind::Enum
                    && !m.variants.is_empty()
                    && m.variants
                        .iter()
                        .all(|v| event_name_set.contains(v.name.as_str()))
            })
            .collect();
        let selected: Vec<&ModelSchema> = if candidates.len() > 1 {
            // Avoid falsely pulling in domain field enums whose variants happen to be a subset
            // of `catalog.events` when other non-field event enums already cover the same events.
            let mut field_referenced: BTreeSet<&str> = BTreeSet::new();
            for m in &catalog.models {
                if m.kind == ModelKind::Struct {
                    for f in &m.fields {
                        let ts = field_ts_type(f);
                        collect_referenced_models(&ts, &existing_names, &mut field_referenced);
                    }
                }
            }
            let non_field: Vec<&ModelSchema> = candidates
                .iter()
                .copied()
                .filter(|m| !field_referenced.contains(m.name.as_str()))
                .collect();
            let all_cand_variants: BTreeSet<&str> = candidates
                .iter()
                .flat_map(|m| m.variants.iter().map(|v| v.name.as_str()))
                .collect();
            let non_field_variants: BTreeSet<&str> = non_field
                .iter()
                .flat_map(|m| m.variants.iter().map(|v| v.name.as_str()))
                .collect();
            if !non_field.is_empty() && non_field_variants == all_cand_variants {
                non_field
            } else {
                candidates
            }
        } else {
            candidates
        };
        let covered: BTreeSet<&str> = selected
            .iter()
            .flat_map(|m| m.variants.iter().map(|v| v.name.as_str()))
            .collect();
        let uncovered = event_name_set.iter().any(|ev| !covered.contains(ev));
        (
            selected.into_iter().map(|m| m.name.as_str()).collect(),
            uncovered,
        )
    };

    let has_ws = !ws_commands.is_empty() || !catalog.events.is_empty();
    let has_http = !routed_ops.is_empty() || !has_ws;

    for reserved in RESERVED_SHARED_CLIENT_EXPORTS {
        if existing_names.contains(reserved) {
            return Err(Error::invalid(
                "TYPESCRIPT_CLIENT_COLLISION",
                format!(
                    "model `{reserved}` collides with generated TypeScript client export `{reserved}`"
                ),
            ));
        }
    }
    if has_http {
        for reserved in RESERVED_HTTP_CLIENT_EXPORTS {
            if existing_names.contains(reserved) {
                return Err(Error::invalid(
                    "TYPESCRIPT_CLIENT_COLLISION",
                    format!(
                        "model `{reserved}` collides with generated TypeScript client export `{reserved}`"
                    ),
                ));
            }
        }
    }
    if has_ws {
        for reserved in RESERVED_WS_CLIENT_EXPORTS {
            if existing_names.contains(reserved) {
                return Err(Error::invalid(
                    "TYPESCRIPT_CLIENT_COLLISION",
                    format!(
                        "model `{reserved}` collides with generated TypeScript client export `{reserved}`"
                    ),
                ));
            }
        }
    }

    let import_spec = match opts.types_import.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(Error::invalid(
                    "INVALID_TYPES_IMPORT",
                    "types_import must be a non-empty module specifier",
                ));
            }
            Some(trimmed)
        }
        None => None,
    };

    let mut seen_op_names: BTreeSet<&str> = BTreeSet::new();
    for op in &routed_ops {
        if !seen_op_names.insert(op.name.as_str()) {
            return Err(Error::invalid(
                "DUPLICATE_OPERATION",
                format!("duplicate routed operation `{}`", op.name),
            ));
        }
    }

    let ws_method_names = resolve_ws_method_names(&ws_commands)?;

    let mut out = String::new();
    if let Some(import_spec) = import_spec {
        write_banner(&mut out, catalog, opts.ts.header.as_deref());
        let mut available_imports: BTreeSet<&str> = existing_names.clone();
        if let Some(ref synth) = synthetic_cmd_model {
            if !existing_names.contains(synth.name.as_str()) {
                available_imports.insert(synth.name.as_str());
            }
        }
        let mut imported: BTreeSet<&str> = BTreeSet::new();
        for op in &routed_ops {
            if op.response.trim() != "()" {
                let ts = rust_type_to_ts(&op.response);
                collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(b) = op.body.as_deref() {
                let ts = rust_type_to_ts(b);
                collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(p) = op.path_params.as_deref() {
                let ts = rust_type_to_ts(p);
                collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(q) = op.query.as_deref() {
                let ts = rust_type_to_ts(q);
                collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(h) = op.headers.as_deref() {
                let ts = rust_type_to_ts(h);
                collect_referenced_models(&ts, &available_imports, &mut imported);
            }
        }
        if has_ws {
            if !ws_commands.is_empty() {
                for name in &ws_command_enum_names {
                    if let Some(&n) = available_imports.get(name) {
                        imported.insert(n);
                    }
                }
                for entry in &ws_commands {
                    if entry.cmd.reply.trim() != "()" {
                        let ts = rust_type_to_ts(&entry.cmd.reply);
                        collect_referenced_models(&ts, &available_imports, &mut imported);
                    }
                    for field in &entry.cmd.fields {
                        let ts = field_ts_type(field);
                        collect_referenced_models(&ts, &available_imports, &mut imported);
                    }
                }
            }
            for name in &ws_event_enum_names {
                if let Some(&n) = available_imports.get(name) {
                    imported.insert(n);
                }
            }
        }
        if !imported.is_empty() {
            let names: Vec<&str> = imported.into_iter().collect();
            let spec_lit = json_literal(import_spec);
            writeln!(
                out,
                "import type {{ {} }} from {spec_lit};\n",
                names.join(", ")
            )
            .expect("write types import");
        }
    } else {
        let decls = render_typescript_with(catalog, &opts.ts)?;
        out.push_str(&decls);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }

    out.push_str(
        "export type PactumFieldIssue = {\n  field: string;\n  code: string;\n  reason: string;\n};\n\n",
    );
    out.push_str(
        "export type PactumErrorBody = {\n  code: string;\n  reason: string;\n  issues?: PactumFieldIssue[] | undefined;\n};\n\n",
    );

    if has_http {
        render_http_client_section(&mut out, &routed_ops, &model_map, &opts.ts.model_overrides);
    }

    if has_ws {
        if has_http && !out.ends_with("\n\n") {
            out.push('\n');
        }
        render_ws_client_section(
            &mut out,
            &ws_command_enum_names,
            &ws_event_enum_names,
            !catalog.events.is_empty(),
            has_uncovered_events,
            &ws_commands,
            &ws_method_names,
            &model_map,
            &opts.ts.model_overrides,
        );
    }

    while out.ends_with("\n\n") {
        out.pop();
    }

    Ok(out)
}

fn render_http_client_section(
    out: &mut String,
    routed_ops: &[&OperationSpec],
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) {
    out.push_str(
        "export type PactumFetch = (input: string, init?: RequestInit) => Promise<Response>;\n\n",
    );
    out.push_str(concat!(
        "export type PactumRequestOptions = Omit<RequestInit, \"method\" | \"body\" | \"headers\"> & {\n",
        "  headers?: HeadersInit | undefined;\n",
        "};\n\n",
    ));
    out.push_str(concat!(
        "export type PactumFetchOptions = {\n",
        "  baseUrl: string;\n",
        "  fetch?: PactumFetch | undefined;\n",
        "  headers?: HeadersInit | (() => HeadersInit | Promise<HeadersInit>) | undefined;\n",
        "  requestInit?: Omit<RequestInit, \"method\" | \"body\" | \"headers\"> | undefined;\n",
        "};\n\n",
    ));

    if routed_ops.is_empty() {
        out.push_str("export const CONTRACT_ROUTES = {} as const;\n\n");
    } else {
        out.push_str("export const CONTRACT_ROUTES = {\n");
        for op in routed_ops {
            let key = format_ts_key(&op.name);
            let method = json_literal(&op.method.as_deref().unwrap_or("GET").to_ascii_uppercase());
            let path = json_literal(op.path.as_deref().unwrap_or("/"));
            let status = op.status.unwrap_or(200);
            writeln!(out, "  {key}: {{ method: {method}, path: {path}, status: {status} }},")
                .expect("write route entry");
        }
        out.push_str("} as const;\n\n");
    }

    out.push_str(concat!(
        "export type PactumRequest = {\n",
        "  operation: keyof typeof CONTRACT_ROUTES;\n",
        "  method: string;\n",
        "  path: string;\n",
        "  status: number;\n",
        "  expectsBody: boolean;\n",
        "  query?: Record<string, unknown> | undefined;\n",
        "  headers?: Record<string, string> | undefined;\n",
        "  body?: unknown;\n",
        "};\n\n",
    ));
    out.push_str(concat!(
        "export type PactumTransport<RequestOptions = PactumRequestOptions> = (\n",
        "  request: PactumRequest,\n",
        "  options?: RequestOptions,\n",
        ") => Promise<unknown>;\n\n",
    ));
    out.push_str(concat!(
        "export type PactumClientOptions<RequestOptions = PactumRequestOptions> =\n",
        "  | { transport: PactumTransport<RequestOptions> }\n",
        "  | (RequestOptions extends PactumRequestOptions ? PactumFetchOptions : never);\n\n",
    ));
    out.push_str(concat!(
        "export class PactumHttpError<Status extends number = number> extends Error {\n",
        "  readonly status: Status;\n",
        "  readonly code: string;\n",
        "  readonly reason: string;\n",
        "  readonly issues: PactumFieldIssue[];\n",
        "  readonly body: PactumErrorBody | string | null;\n",
        "  readonly response: Response;\n",
        "\n",
        "  constructor(status: Status, response: Response, body: PactumErrorBody | string | null) {\n",
        "    const structured =\n",
        "      body !== null &&\n",
        "      typeof body === \"object\" &&\n",
        "      typeof body.code === \"string\" &&\n",
        "      typeof body.reason === \"string\";\n",
        "    const code = structured ? body.code : `HTTP_${status}`;\n",
        "    const reason = structured\n",
        "      ? body.reason\n",
        "      : response.statusText ||\n",
        "        (typeof body === \"string\" && body.trim() ? body.trim().slice(0, 200) : `HTTP ${status}`);\n",
        "    super(`${code}: ${reason}`);\n",
        "    this.name = \"PactumHttpError\";\n",
        "    this.status = status;\n",
        "    this.code = code;\n",
        "    this.reason = reason;\n",
        "    this.issues = structured && Array.isArray(body.issues) ? body.issues : [];\n",
        "    this.body = body;\n",
        "    this.response = response;\n",
        "    Object.setPrototypeOf(this, new.target.prototype);\n",
        "  }\n",
        "}\n\n",
    ));

    let parsed_paths: Vec<Vec<PathSegment>> = routed_ops
        .iter()
        .map(|op| parse_client_path_segments(op.path.as_deref().unwrap_or("/")))
        .collect();
    let uses_param = parsed_paths
        .iter()
        .any(|segs| segs.iter().any(|s| matches!(s, PathSegment::Param(_))));
    let uses_wildcard = parsed_paths
        .iter()
        .any(|segs| segs.iter().any(|s| matches!(s, PathSegment::Wildcard(_))));
    let uses_headers = routed_ops.iter().any(|op| op.headers.is_some());

    out.push_str(concat!(
        "function joinUrl(baseUrl: string, path: string): string {\n",
        "  const base = baseUrl.replace(/\\/+$/, \"\");\n",
        "  const rel = path.startsWith(\"/\") ? path : `/${path}`;\n",
        "  return `${base}${rel}`;\n",
        "}\n\n",
    ));
    if uses_param {
        out.push_str(concat!(
            "function encodePathParam(name: string, value: unknown): string {\n",
            "  const str = String(value);\n",
            "  if (str === \"\" || str === \".\" || str === \"..\") {\n",
            "    throw new Error(`Invalid path parameter \"${name}\": ${JSON.stringify(str)}`);\n",
            "  }\n",
            "  return encodeURIComponent(str);\n",
            "}\n\n",
        ));
    }
    if uses_wildcard {
        out.push_str(concat!(
            "function encodeWildcard(name: string, value: unknown): string {\n",
            "  const raw = String(value);\n",
            "  const trimmed = raw.startsWith(\"/\") ? raw.slice(1) : raw;\n",
            "  const segments = trimmed.split(\"/\");\n",
            "  if (segments.length === 0 || segments.some((seg) => seg === \"\" || seg === \".\" || seg === \"..\")) {\n",
            "    throw new Error(`Invalid wildcard parameter \"${name}\": ${JSON.stringify(raw)}`);\n",
            "  }\n",
            "  return segments.map((seg) => encodeURIComponent(seg)).join(\"/\");\n",
            "}\n\n",
        ));
    }
    if uses_headers {
        out.push_str(concat!(
            "function normalizeHeaders(src: Record<string, unknown> | undefined): Record<string, string> | undefined {\n",
            "  if (!src) return undefined;\n",
            "  const out: Record<string, string> = {};\n",
            "  let hasAny = false;\n",
            "  for (const [k, v] of Object.entries(src)) {\n",
            "    if (v !== undefined && v !== null) {\n",
            "      out[k] = String(v);\n",
            "      hasAny = true;\n",
            "    }\n",
            "  }\n",
            "  return hasAny ? out : undefined;\n",
            "}\n\n",
        ));
    }
    out.push_str(concat!(
        "function appendQuery(url: string, query?: Record<string, unknown> | undefined): string {\n",
        "  if (!query) return url;\n",
        "  const params = new URLSearchParams();\n",
        "  for (const [k, v] of Object.entries(query)) {\n",
        "    if (v === undefined || v === null) continue;\n",
        "    if (Array.isArray(v)) {\n",
        "      for (const item of v) {\n",
        "        if (item !== undefined && item !== null) {\n",
        "          params.append(k, String(item));\n",
        "        }\n",
        "      }\n",
        "    } else {\n",
        "      params.append(k, String(v));\n",
        "    }\n",
        "  }\n",
        "  const qs = params.toString();\n",
        "  if (!qs) return url;\n",
        "  return url.includes(\"?\") ? `${url}&${qs}` : `${url}?${qs}`;\n",
        "}\n\n",
        "function applyHeadersInit(out: Record<string, string>, src: HeadersInit | undefined): void {\n",
        "  if (!src) return;\n",
        "  if (typeof Headers !== \"undefined\" && src instanceof Headers) {\n",
        "    src.forEach((value, key) => {\n",
        "      out[key.toLowerCase()] = value;\n",
        "    });\n",
        "  } else if (Array.isArray(src)) {\n",
        "    for (const [k, v] of src) {\n",
        "      out[k.toLowerCase()] = v;\n",
        "    }\n",
        "  } else {\n",
        "    for (const [k, v] of Object.entries(src)) {\n",
        "      if (v !== undefined) {\n",
        "        out[k.toLowerCase()] = v;\n",
        "      }\n",
        "    }\n",
        "  }\n",
        "}\n\n",
        "async function resolveHeaders(\n",
        "  defaultHeaders: PactumFetchOptions[\"headers\"] | undefined,\n",
        "  opHeaders: Record<string, string> | undefined,\n",
        "  initHeaders: HeadersInit | undefined,\n",
        "  hasBody: boolean,\n",
        "): Promise<Record<string, string>> {\n",
        "  const out: Record<string, string> = {};\n",
        "  const base = typeof defaultHeaders === \"function\" ? await defaultHeaders() : defaultHeaders;\n",
        "  applyHeadersInit(out, base);\n",
        "  if (hasBody && !(\"content-type\" in out)) {\n",
        "    out[\"content-type\"] = \"application/json\";\n",
        "  }\n",
        "  applyHeadersInit(out, opHeaders);\n",
        "  applyHeadersInit(out, initHeaders);\n",
        "  return out;\n",
        "}\n\n",
        "async function parseErrorBody(res: Response): Promise<PactumErrorBody | string | null> {\n",
        "  const text = await res.text();\n",
        "  if (!text) return null;\n",
        "  try {\n",
        "    const parsed: unknown = JSON.parse(text);\n",
        "    if (\n",
        "      parsed !== null &&\n",
        "      typeof parsed === \"object\" &&\n",
        "      typeof (parsed as Record<string, unknown>).code === \"string\" &&\n",
        "      typeof (parsed as Record<string, unknown>).reason === \"string\"\n",
        "    ) {\n",
        "      return parsed as PactumErrorBody;\n",
        "    }\n",
        "  } catch {\n",
        "    // Non-JSON error body; fall back to raw text.\n",
        "  }\n",
        "  return text;\n",
        "}\n\n",
        "export function createFetchTransport(\n",
        "  options: PactumFetchOptions,\n",
        "): PactumTransport<PactumRequestOptions> {\n",
        "  const fetcher: PactumFetch =\n",
        "    options.fetch ?? ((input, init) => globalThis.fetch(input, init));\n",
        "  return async (req: PactumRequest, init?: PactumRequestOptions): Promise<unknown> => {\n",
        "    const url = appendQuery(joinUrl(options.baseUrl, req.path), req.query);\n",
        "    const hasBody = req.body !== undefined;\n",
        "    const headers = await resolveHeaders(options.headers, req.headers, init?.headers, hasBody);\n",
        "    const { headers: _ignoredHeaders, ...perCallInit } = init ?? {};\n",
        "    const fetchInit: RequestInit = {\n",
        "      ...(options.requestInit ?? {}),\n",
        "      ...perCallInit,\n",
        "      method: req.method,\n",
        "      headers,\n",
        "    };\n",
        "    if (hasBody) {\n",
        "      fetchInit.body = JSON.stringify(req.body);\n",
        "    }\n",
        "    const res = await fetcher(url, fetchInit);\n",
        "    if (!res.ok) {\n",
        "      throw new PactumHttpError(res.status, res, await parseErrorBody(res));\n",
        "    }\n",
        "    if (!req.expectsBody || res.status === 204) {\n",
        "      await res.body?.cancel();\n",
        "      return undefined;\n",
        "    }\n",
        "    const text = await res.text();\n",
        "    return text ? JSON.parse(text) : undefined;\n",
        "  };\n",
        "}\n\n",
    ));

    let method_names = resolve_client_method_names(routed_ops);
    let methods: Vec<ClientMethodMeta<'_>> = routed_ops
        .iter()
        .zip(parsed_paths.iter())
        .zip(method_names.iter())
        .map(|((op, segs), method_name)| {
            build_client_method_meta(op, segs, method_name, model_map, model_overrides)
        })
        .collect();

    if methods.is_empty() {
        out.push_str(
            "export type ContractClient<_RequestOptions = PactumRequestOptions> = Record<string, never>;\n\n",
        );
        out.push_str(concat!(
            "export function createClient(options: PactumFetchOptions): ContractClient<PactumRequestOptions>;\n",
            "export function createClient<RequestOptions = PactumRequestOptions>(\n",
            "  options: { transport: PactumTransport<RequestOptions> },\n",
            "): ContractClient<RequestOptions>;\n",
            "export function createClient<RequestOptions = PactumRequestOptions>(\n",
            "  options: PactumClientOptions<RequestOptions>,\n",
            "): ContractClient<RequestOptions>;\n",
            "export function createClient<RequestOptions = PactumRequestOptions>(\n",
            "  _options: PactumClientOptions<RequestOptions>,\n",
            "): ContractClient<RequestOptions> {\n",
            "  return {};\n",
            "}\n",
        ));
    } else {
        out.push_str("export type ContractClient<RequestOptions = PactumRequestOptions> = {\n");
        for meta in &methods {
            render_client_method_sig(out, meta);
        }
        out.push_str("};\n\n");

        out.push_str(concat!(
            "export function createClient(options: PactumFetchOptions): ContractClient<PactumRequestOptions>;\n",
            "export function createClient<RequestOptions = PactumRequestOptions>(\n",
            "  options: { transport: PactumTransport<RequestOptions> },\n",
            "): ContractClient<RequestOptions>;\n",
            "export function createClient<RequestOptions = PactumRequestOptions>(\n",
            "  options: PactumClientOptions<RequestOptions>,\n",
            "): ContractClient<RequestOptions>;\n",
            "export function createClient<RequestOptions = PactumRequestOptions>(\n",
            "  options: PactumClientOptions<RequestOptions>,\n",
            "): ContractClient<RequestOptions> {\n",
            "  const transport: PactumTransport<RequestOptions> =\n",
            "    \"transport\" in options\n",
            "      ? options.transport\n",
            "      : (createFetchTransport(options) as unknown as PactumTransport<RequestOptions>);\n",
            "  return {\n",
        ));
        for meta in &methods {
            render_client_method_impl(out, meta, model_map);
        }
        out.push_str("  };\n}\n");
    }
}

fn resolve_ws_method_names(cmds: &[WsCommandEntry<'_>]) -> Result<Vec<String>, Error> {
    let mut raw_seen: BTreeSet<&str> = BTreeSet::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut candidates: Vec<String> = Vec::with_capacity(cmds.len());
    for entry in cmds {
        if !raw_seen.insert(entry.cmd.name.as_str()) {
            return Err(Error::invalid(
                "DUPLICATE_COMMAND",
                format!("duplicate command `{}`", entry.cmd.name),
            ));
        }
        let camel = to_lower_camel_case(&entry.cmd.name);
        let base = if camel.is_empty() {
            entry.cmd.name.clone()
        } else {
            camel
        };
        let chosen = if RESERVED_WS_CLIENT_METHODS.contains(&base.as_str()) {
            format!("{base}Command")
        } else {
            base
        };
        *counts.entry(chosen.clone()).or_insert(0) += 1;
        candidates.push(chosen);
    }

    let mut final_names: Vec<String> = Vec::with_capacity(cmds.len());
    let mut final_seen: BTreeSet<String> = BTreeSet::new();
    for (entry, cand) in cmds.iter().zip(candidates) {
        let mut resolved = if counts.get(&cand).copied().unwrap_or(0) > 1 {
            entry.cmd.name.clone()
        } else {
            cand
        };
        if RESERVED_WS_CLIENT_METHODS.contains(&resolved.as_str()) {
            resolved = format!("{resolved}Command");
        }
        if !final_seen.insert(resolved.clone()) {
            return Err(Error::invalid(
                "DUPLICATE_COMMAND",
                format!("command `{}` collides with another WebSocket client method `{resolved}`", entry.cmd.name),
            ));
        }
        final_names.push(resolved);
    }
    Ok(final_names)
}

fn is_flattenable_object_type(
    ty: &str,
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) -> bool {
    let inner = strip_generic_wrapper(
        ty,
        &["Option", "core::option::Option", "std::option::Option"],
    )
    .unwrap_or(ty);
    if strip_generic_wrapper(
        inner,
        &[
            "BTreeMap",
            "std::collections::BTreeMap",
            "alloc::collections::BTreeMap",
            "HashMap",
            "std::collections::HashMap",
            "IndexMap",
            "indexmap::IndexMap",
        ],
    )
    .is_some()
    {
        return true;
    }
    let short = inner.rsplit("::").next().unwrap_or(inner);
    let Some(model) = model_map.get(short).copied() else {
        return false;
    };
    model.kind == ModelKind::Struct
        && model.ts_type.is_none()
        && !model_overrides.contains_key(&model.name)
}

fn fields_all_optional(
    fields: &[FieldSchema],
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) -> bool {
    for f in fields {
        if f.flatten {
            if f.ts_type.is_some() {
                return false;
            }
            if f.optional {
                if !is_flattenable_object_type(&f.type_name, model_map, model_overrides) {
                    return false;
                }
                continue;
            }
            let inner = strip_generic_wrapper(
                &f.type_name,
                &["Option", "core::option::Option", "std::option::Option"],
            )
            .unwrap_or(&f.type_name);
            let mut visited = BTreeSet::new();
            if !model_all_fields_optional(inner, model_map, model_overrides, &mut visited) {
                return false;
            }
        } else if !f.optional {
            return false;
        }
    }
    true
}

fn render_inline_object_type(fields: &[FieldSchema]) -> String {
    let own = own_fields(fields);
    let flat = flat_types(fields);
    let own_str = if own.is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = own
            .iter()
            .map(|f| {
                let key = format_ts_key(&f.name);
                let opt = if f.optional { "?" } else { "" };
                let ty = field_ts_type(f);
                format!("{key}{opt}: {ty}")
            })
            .collect();
        format!("{{ {} }}", parts.join("; "))
    };
    match (own_str.is_empty(), flat.is_empty()) {
        (true, true) => "Record<string, never>".to_string(),
        (false, true) => own_str,
        (true, false) => flat.join(" & "),
        (false, false) => format!("{own_str} & {}", flat.join(" & ")),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_ws_client_section(
    out: &mut String,
    cmd_enum_names: &[&str],
    event_enum_names: &[&str],
    has_events: bool,
    has_uncovered_events: bool,
    ws_commands: &[WsCommandEntry<'_>],
    ws_method_names: &[String],
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) {
    out.push_str(concat!(
        "export type PactumClientEnvelope<C> = {\n",
        "  id: string;\n",
        "  command: C;\n",
        "};\n\n",
        "export type PactumServerEnvelope<R, E> =\n",
        "  | { frame: \"reply\"; id: string; reply: R }\n",
        "  | { frame: \"event\"; event: E }\n",
        "  | {\n",
        "      frame: \"error\";\n",
        "      id?: string | null | undefined;\n",
        "      code: string;\n",
        "      reason: string;\n",
        "      issues?: PactumFieldIssue[] | undefined;\n",
        "    };\n\n",
        "export class PactumWsError extends Error {\n",
        "  readonly code: string;\n",
        "  readonly reason: string;\n",
        "  readonly issues: PactumFieldIssue[];\n",
        "  readonly id: string | null;\n",
        "\n",
        "  constructor(code: string, reason: string, issues: PactumFieldIssue[] = [], id: string | null = null) {\n",
        "    super(`${code}: ${reason}`);\n",
        "    this.name = \"PactumWsError\";\n",
        "    this.code = code;\n",
        "    this.reason = reason;\n",
        "    this.issues = issues;\n",
        "    this.id = id;\n",
        "    Object.setPrototypeOf(this, new.target.prototype);\n",
        "  }\n",
        "}\n\n",
        "export type PactumWsWirePayload = string | ArrayBuffer | Uint8Array;\n\n",
        "export type PactumWsSocketLike = {\n",
        "  readonly readyState?: number | undefined;\n",
        "  send(data: string | ArrayBuffer | ArrayBufferView): void;\n",
        "  close(code?: number, reason?: string): void;\n",
        "  addEventListener(type: \"open\", listener: (event: unknown) => void): void;\n",
        "  addEventListener(type: \"message\", listener: (event: unknown) => void): void;\n",
        "  addEventListener(type: \"error\", listener: (event: unknown) => void): void;\n",
        "  addEventListener(type: \"close\", listener: (event: unknown) => void): void;\n",
        "  removeEventListener(type: \"open\", listener: (event: unknown) => void): void;\n",
        "  removeEventListener(type: \"message\", listener: (event: unknown) => void): void;\n",
        "  removeEventListener(type: \"error\", listener: (event: unknown) => void): void;\n",
        "  removeEventListener(type: \"close\", listener: (event: unknown) => void): void;\n",
        "};\n\n",
        "export type PactumWsSendOptions = {\n",
        "  timeoutMs?: number | undefined;\n",
        "  signal?: AbortSignal | undefined;\n",
        "  id?: string | undefined;\n",
        "};\n\n",
        "export type PactumWsTransport<SendOptions = PactumWsSendOptions> = {\n",
        "  send(frame: PactumClientEnvelope<unknown>, options?: SendOptions): void | Promise<void>;\n",
        "  onFrame(listener: (frame: PactumServerEnvelope<unknown, unknown>) => void): () => void;\n",
        "  onClose?(listener: (reason?: unknown) => void): () => void;\n",
        "  onError?(listener: (error: unknown) => void): () => void;\n",
        "  close?(code?: number, reason?: string): void | Promise<void>;\n",
        "};\n\n",
        "export type PactumWebSocketOptions = (\n",
        "  | {\n",
        "      url: string;\n",
        "      protocols?: string | string[] | undefined;\n",
        "      WebSocket?: (new (url: string, protocols?: string | string[]) => PactumWsSocketLike) | undefined;\n",
        "      socket?: undefined;\n",
        "    }\n",
        "  | {\n",
        "      socket: PactumWsSocketLike;\n",
        "      url?: undefined;\n",
        "      protocols?: undefined;\n",
        "      WebSocket?: undefined;\n",
        "    }\n",
        ") & {\n",
        "  encode?: ((frame: PactumClientEnvelope<unknown>) => PactumWsWirePayload) | undefined;\n",
        "  decode?:\n",
        "    | ((data: unknown) => PactumServerEnvelope<unknown, unknown> | null | Promise<PactumServerEnvelope<unknown, unknown> | null>)\n",
        "    | undefined;\n",
        "};\n\n",
        "export type PactumWsClientOptions<SendOptions extends PactumWsSendOptions = PactumWsSendOptions> =\n",
        "  | {\n",
        "      transport: PactumWsTransport<SendOptions>;\n",
        "      defaultTimeoutMs?: number | undefined;\n",
        "      makeId?: (() => string) | undefined;\n",
        "    }\n",
        "  | (PactumWsSendOptions extends SendOptions\n",
        "      ? PactumWebSocketOptions & {\n",
        "          defaultTimeoutMs?: number | undefined;\n",
        "          makeId?: (() => string) | undefined;\n",
        "        }\n",
        "      : never);\n\n",
        "function parseDefaultWsJson(text: string): PactumServerEnvelope<unknown, unknown> | null {\n",
        "  if (!text) return null;\n",
        "  const parsed: unknown = JSON.parse(text);\n",
        "  if (parsed === null || typeof parsed !== \"object\") return null;\n",
        "  const obj = parsed as Record<string, unknown>;\n",
        "  if (obj.frame === \"reply\" && typeof obj.id === \"string\" && \"reply\" in obj) {\n",
        "    return parsed as PactumServerEnvelope<unknown, unknown>;\n",
        "  }\n",
        "  if (obj.frame === \"event\" && \"event\" in obj) {\n",
        "    return parsed as PactumServerEnvelope<unknown, unknown>;\n",
        "  }\n",
        "  if (obj.frame === \"error\" && typeof obj.code === \"string\" && typeof obj.reason === \"string\") {\n",
        "    return parsed as PactumServerEnvelope<unknown, unknown>;\n",
        "  }\n",
        "  return null;\n",
        "}\n\n",
        "function decodeDefaultWsFrame(\n",
        "  data: unknown,\n",
        "): PactumServerEnvelope<unknown, unknown> | null | Promise<PactumServerEnvelope<unknown, unknown> | null> {\n",
        "  if (typeof data === \"string\") {\n",
        "    return parseDefaultWsJson(data);\n",
        "  }\n",
        "  if (data instanceof ArrayBuffer) {\n",
        "    return parseDefaultWsJson(new TextDecoder().decode(new Uint8Array(data)));\n",
        "  }\n",
        "  if (ArrayBuffer.isView(data)) {\n",
        "    return parseDefaultWsJson(\n",
        "      new TextDecoder().decode(new Uint8Array(data.buffer, data.byteOffset, data.byteLength)),\n",
        "    );\n",
        "  }\n",
        "  if (data !== null && typeof data === \"object\" && typeof (data as { text?: unknown }).text === \"function\") {\n",
        "    return (data as { text(): Promise<string> }).text().then(parseDefaultWsJson);\n",
        "  }\n",
        "  return null;\n",
        "}\n\n",
        "export function createWebSocketTransport(\n",
        "  options: PactumWebSocketOptions,\n",
        "): PactumWsTransport<PactumWsSendOptions> {\n",
        "  const socket: PactumWsSocketLike =\n",
        "    options.socket !== undefined\n",
        "      ? options.socket\n",
        "      : (() => {\n",
        "          const WsCtor =\n",
        "            options.WebSocket ??\n",
        "            ((globalThis as { WebSocket?: unknown }).WebSocket as\n",
        "              | (new (url: string, protocols?: string | string[]) => PactumWsSocketLike)\n",
        "              | undefined);\n",
        "          if (!WsCtor) {\n",
        "            throw new PactumWsError(\n",
        "              \"WEBSOCKET_UNAVAILABLE\",\n",
        "              \"No WebSocket implementation available; pass options.WebSocket or options.socket\",\n",
        "            );\n",
        "          }\n",
        "          return options.protocols !== undefined\n",
        "            ? new WsCtor(options.url, options.protocols)\n",
        "            : new WsCtor(options.url);\n",
        "        })();\n",
        "\n",
        "  const frameListeners = new Set<(frame: PactumServerEnvelope<unknown, unknown>) => void>();\n",
        "  const closeListeners = new Set<(reason?: unknown) => void>();\n",
        "  const errorListeners = new Set<(error: unknown) => void>();\n",
        "  const pendingQueue: Array<{\n",
        "    payload: PactumWsWirePayload;\n",
        "    resolve: () => void;\n",
        "    reject: (err: unknown) => void;\n",
        "  }> = [];\n",
        "  let closing = socket.readyState === 2 || socket.readyState === 3;\n",
        "  let closed = socket.readyState === 3;\n",
        "  let decodeTail: Promise<void> = Promise.resolve();\n",
        "\n",
        "  const emitError = (err: unknown) => {\n",
        "    for (const listener of Array.from(errorListeners)) {\n",
        "      try {\n",
        "        listener(err);\n",
        "      } catch {\n",
        "        // Isolate error listener failures.\n",
        "      }\n",
        "    }\n",
        "  };\n",
        "\n",
        "  const rejectPendingQueue = (err: PactumWsError) => {\n",
        "    while (pendingQueue.length > 0) {\n",
        "      const item = pendingQueue.shift();\n",
        "      if (item) item.reject(err);\n",
        "    }\n",
        "  };\n",
        "\n",
        "  const dispatchFrame = (frame: PactumServerEnvelope<unknown, unknown> | null) => {\n",
        "    if (closed || !frame) return;\n",
        "    for (const listener of Array.from(frameListeners)) {\n",
        "      try {\n",
        "        listener(frame);\n",
        "      } catch (err) {\n",
        "        emitError(err);\n",
        "      }\n",
        "    }\n",
        "  };\n",
        "\n",
        "  const handleOpen = () => {\n",
        "    while (pendingQueue.length > 0) {\n",
        "      if (closed || closing || socket.readyState === 2 || socket.readyState === 3) {\n",
        "        rejectPendingQueue(new PactumWsError(\"SOCKET_CLOSED\", \"WebSocket is closed\"));\n",
        "        return;\n",
        "      }\n",
        "      const next = pendingQueue.shift();\n",
        "      if (!next) continue;\n",
        "      try {\n",
        "        socket.send(next.payload);\n",
        "        next.resolve();\n",
        "      } catch (err) {\n",
        "        next.reject(err);\n",
        "        emitError(err);\n",
        "      }\n",
        "    }\n",
        "  };\n",
        "\n",
        "  const handleMessage = (ev: unknown) => {\n",
        "    if (closed) return;\n",
        "    const raw =\n",
        "      ev !== null && typeof ev === \"object\" && \"data\" in ev\n",
        "        ? (ev as { data: unknown }).data\n",
        "        : ev;\n",
        "    try {\n",
        "      const decoded = options.decode ? options.decode(raw) : decodeDefaultWsFrame(raw);\n",
        "      if (decoded && typeof (decoded as Promise<unknown>).then === \"function\") {\n",
        "        const promise = decoded as Promise<PactumServerEnvelope<unknown, unknown> | null>;\n",
        "        decodeTail = decodeTail.then(() =>\n",
        "          promise.then(\n",
        "            (frame) => {\n",
        "              if (!closed) dispatchFrame(frame);\n",
        "            },\n",
        "            (err) => {\n",
        "              if (!closed) emitError(err);\n",
        "            },\n",
        "          ),\n",
        "        );\n",
        "      } else {\n",
        "        dispatchFrame(decoded as PactumServerEnvelope<unknown, unknown> | null);\n",
        "      }\n",
        "    } catch (err) {\n",
        "      if (!closed) emitError(err);\n",
        "    }\n",
        "  };\n",
        "\n",
        "  const handleError = (ev: unknown) => {\n",
        "    if (!closed) emitError(ev);\n",
        "  };\n",
        "\n",
        "  const handleClose = (ev: unknown) => {\n",
        "    if (closed) return;\n",
        "    closed = true;\n",
        "    closing = true;\n",
        "    rejectPendingQueue(new PactumWsError(\"SOCKET_CLOSED\", \"WebSocket is closed\"));\n",
        "    socket.removeEventListener(\"open\", handleOpen);\n",
        "    socket.removeEventListener(\"message\", handleMessage);\n",
        "    socket.removeEventListener(\"error\", handleError);\n",
        "    socket.removeEventListener(\"close\", handleClose);\n",
        "    for (const listener of Array.from(closeListeners)) {\n",
        "      try {\n",
        "        listener(ev);\n",
        "      } catch {\n",
        "        // Isolate close listener failures.\n",
        "      }\n",
        "    }\n",
        "  };\n",
        "\n",
        "  if (!closed) {\n",
        "    socket.addEventListener(\"open\", handleOpen);\n",
        "    socket.addEventListener(\"message\", handleMessage);\n",
        "    socket.addEventListener(\"error\", handleError);\n",
        "    socket.addEventListener(\"close\", handleClose);\n",
        "  }\n",
        "\n",
        "  return {\n",
        "    send(frame: PactumClientEnvelope<unknown>) {\n",
        "      if (closed || closing || socket.readyState === 2 || socket.readyState === 3) {\n",
        "        throw new PactumWsError(\"SOCKET_CLOSED\", \"WebSocket is closed\");\n",
        "      }\n",
        "      const payload: PactumWsWirePayload = options.encode\n",
        "        ? options.encode(frame)\n",
        "        : JSON.stringify(frame);\n",
        "      if (socket.readyState === 0) {\n",
        "        return new Promise<void>((resolve, reject) => {\n",
        "          pendingQueue.push({ payload, resolve, reject });\n",
        "        });\n",
        "      }\n",
        "      socket.send(payload);\n",
        "    },\n",
        "    onFrame(listener) {\n",
        "      frameListeners.add(listener);\n",
        "      return () => {\n",
        "        frameListeners.delete(listener);\n",
        "      };\n",
        "    },\n",
        "    onClose(listener) {\n",
        "      closeListeners.add(listener);\n",
        "      return () => {\n",
        "        closeListeners.delete(listener);\n",
        "      };\n",
        "    },\n",
        "    onError(listener) {\n",
        "      errorListeners.add(listener);\n",
        "      return () => {\n",
        "        errorListeners.delete(listener);\n",
        "      };\n",
        "    },\n",
        "    close(code?: number, reason?: string) {\n",
        "      if (closed || closing) {\n",
        "        if (!closed && (socket.readyState === 3 || socket.readyState === undefined)) {\n",
        "          handleClose(reason);\n",
        "        }\n",
        "        return;\n",
        "      }\n",
        "      closing = true;\n",
        "      rejectPendingQueue(new PactumWsError(\"SOCKET_CLOSED\", \"WebSocket is closed\"));\n",
        "      try {\n",
        "        if (code !== undefined && reason !== undefined) {\n",
        "          socket.close(code, reason);\n",
        "        } else if (code !== undefined) {\n",
        "          socket.close(code);\n",
        "        } else {\n",
        "          socket.close();\n",
        "        }\n",
        "      } finally {\n",
        "        if (!closed && (socket.readyState === 3 || socket.readyState === undefined)) {\n",
        "          handleClose(reason);\n",
        "        }\n",
        "      }\n",
        "    },\n",
        "  };\n",
        "}\n\n",
    ));

    let event_ts = if !event_enum_names.is_empty() {
        if has_uncovered_events {
            format!("{} | unknown", event_enum_names.join(" | "))
        } else {
            event_enum_names.join(" | ")
        }
    } else if has_events {
        "unknown".to_string()
    } else {
        "never".to_string()
    };

    let has_commands = !ws_commands.is_empty();
    let cmd_union_ts = if cmd_enum_names.is_empty() {
        "never".to_string()
    } else {
        cmd_enum_names.join(" | ")
    };

    let reply_union_ts = if ws_commands.is_empty() {
        "never".to_string()
    } else {
        let mut replies: Vec<String> = Vec::new();
        for entry in ws_commands {
            let r = if entry.cmd.reply.trim() == "()" {
                "void".to_string()
            } else {
                rust_type_to_ts(&entry.cmd.reply)
            };
            if !replies.contains(&r) {
                replies.push(r);
            }
        }
        replies.join(" | ")
    };

    let send_opts_param = if has_commands {
        "SendOptions"
    } else {
        "_SendOptions"
    };

    writeln!(
        out,
        "export type ContractWsClient<{send_opts_param} extends PactumWsSendOptions = PactumWsSendOptions> = {{"
    )
    .expect("write ContractWsClient start");
    if has_commands {
        writeln!(
            out,
            "  /** Send a raw typed command envelope and await its correlated reply. */\n  send(command: {cmd_union_ts}, init?: SendOptions): Promise<{reply_union_ts}>;"
        )
        .expect("write ws send sig");
    }
    writeln!(
        out,
        "  /** Subscribe to typed server-pushed events. Returns an unsubscribe function. */\n  onEvent(listener: (event: {event_ts}) => void): () => void;"
    )
    .expect("write ws onEvent sig");
    out.push_str(concat!(
        "  /** Subscribe to uncorrelated server errors (`PactumWsError`) or transport errors. Returns an unsubscribe function. */\n",
        "  onError(listener: (error: unknown) => void): () => void;\n",
        "  /** Subscribe to transport close notifications. Returns an unsubscribe function. */\n",
        "  onClose(listener: (reason?: unknown) => void): () => void;\n",
        "  /** Close the underlying transport and reject any pending commands. */\n",
        "  close(code?: number, reason?: string): void | Promise<void>;\n",
    ));

    for (entry, method_name) in ws_commands.iter().zip(ws_method_names.iter()) {
        let method_key = format_ts_key(method_name);
        let is_unit_reply = entry.cmd.reply.trim() == "()";
        let reply_ts = if is_unit_reply {
            "void".to_string()
        } else {
            rust_type_to_ts(&entry.cmd.reply)
        };
        write_jsdoc(out, "  ", entry.cmd.doc.as_deref(), entry.cmd.deprecated);
        if entry.cmd.fields.is_empty() {
            writeln!(
                out,
                "  {method_key}(init?: SendOptions): Promise<{reply_ts}>;"
            )
            .expect("write unit ws cmd sig");
        } else {
            let input_ty = render_inline_object_type(&entry.cmd.fields);
            let opt_mark = if fields_all_optional(&entry.cmd.fields, model_map, model_overrides) {
                "?"
            } else {
                ""
            };
            writeln!(
                out,
                "  {method_key}(input{opt_mark}: {input_ty}, init?: SendOptions): Promise<{reply_ts}>;"
            )
            .expect("write payload ws cmd sig");
        }
    }
    out.push_str("};\n\n");

    out.push_str(concat!(
        "export function createWsClient(\n",
        "  options: PactumWebSocketOptions & {\n",
        "    defaultTimeoutMs?: number | undefined;\n",
        "    makeId?: (() => string) | undefined;\n",
        "  },\n",
        "): ContractWsClient<PactumWsSendOptions>;\n",
        "export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(\n",
        "  options: {\n",
        "    transport: PactumWsTransport<SendOptions>;\n",
        "    defaultTimeoutMs?: number | undefined;\n",
        "    makeId?: (() => string) | undefined;\n",
        "  },\n",
        "): ContractWsClient<SendOptions>;\n",
        "export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(\n",
        "  options: PactumWsClientOptions<SendOptions>,\n",
        "): ContractWsClient<SendOptions>;\n",
        "export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(\n",
        "  options: PactumWsClientOptions<SendOptions>,\n",
        "): ContractWsClient<SendOptions> {\n",
        "  const transport: PactumWsTransport<SendOptions> =\n",
        "    \"transport\" in options && options.transport !== undefined\n",
        "      ? options.transport\n",
        "      : (createWebSocketTransport(\n",
        "          options as PactumWebSocketOptions,\n",
        "        ) as unknown as PactumWsTransport<SendOptions>);\n",
    ));

    writeln!(
        out,
        "  const eventListeners = new Set<(event: {event_ts}) => void>();"
    )
    .expect("write eventListeners");
    out.push_str(concat!(
        "  const errorListeners = new Set<(error: unknown) => void>();\n",
        "  const closeListeners = new Set<(reason?: unknown) => void>();\n",
        "  let closed = false;\n",
        "  let unsubFrame: (() => void) | undefined;\n",
        "  let unsubClose: (() => void) | undefined;\n",
        "  let unsubError: (() => void) | undefined;\n",
    ));

    if has_commands {
        out.push_str(concat!(
            "  const pending = new Map<string, { resolve: (value: unknown) => void; reject: (err: unknown) => void }>();\n",
            "  let seq = 0;\n",
            "  const makeId = options.makeId ?? (() => `req_${++seq}`);\n",
            "\n",
            "  const rejectAllPending = (err: PactumWsError) => {\n",
            "    for (const entry of Array.from(pending.values())) {\n",
            "      entry.reject(err);\n",
            "    }\n",
            "    pending.clear();\n",
            "  };\n",
        ));
    }

    out.push_str(concat!(
        "\n",
        "  const emitError = (err: unknown) => {\n",
        "    for (const listener of Array.from(errorListeners)) {\n",
        "      try {\n",
        "        listener(err);\n",
        "      } catch {\n",
        "        // Isolate error listener failures.\n",
        "      }\n",
        "    }\n",
        "  };\n\n",
        "  const detachTransport = () => {\n",
        "    if (unsubFrame) {\n",
        "      const fn = unsubFrame;\n",
        "      unsubFrame = undefined;\n",
        "      fn();\n",
        "    }\n",
        "    if (unsubClose) {\n",
        "      const fn = unsubClose;\n",
        "      unsubClose = undefined;\n",
        "      fn();\n",
        "    }\n",
        "    if (unsubError) {\n",
        "      const fn = unsubError;\n",
        "      unsubError = undefined;\n",
        "      fn();\n",
        "    }\n",
        "  };\n\n",
        "  const handleClosed = (reason?: unknown) => {\n",
        "    if (closed) return;\n",
        "    closed = true;\n",
        "    detachTransport();\n",
    ));
    if has_commands {
        out.push_str(
            "    rejectAllPending(new PactumWsError(\"SOCKET_CLOSED\", \"WebSocket transport closed\"));\n",
        );
    }
    out.push_str(concat!(
        "    for (const listener of Array.from(closeListeners)) {\n",
        "      try {\n",
        "        listener(reason);\n",
        "      } catch {\n",
        "        // Isolate close listener failures.\n",
        "      }\n",
        "    }\n",
        "  };\n\n",
        "  unsubFrame = transport.onFrame((frame) => {\n",
        "    if (closed) return;\n",
    ));
    if has_commands {
        out.push_str(concat!(
            "    if (frame.frame === \"reply\") {\n",
            "      if (typeof frame.id === \"string\") {\n",
            "        const entry = pending.get(frame.id);\n",
            "        if (entry) {\n",
            "          entry.resolve(frame.reply);\n",
            "        }\n",
            "      }\n",
            "      return;\n",
            "    }\n",
        ));
    }
    writeln!(
        out,
        "    if (frame.frame === \"event\") {{\n      for (const listener of Array.from(eventListeners)) {{\n        try {{\n          listener(frame.event as {event_ts});\n        }} catch (err) {{\n          emitError(err);\n        }}\n      }}\n      return;\n    }}"
    )
    .expect("write event branch");
    out.push_str(concat!(
        "    if (frame.frame === \"error\") {\n",
        "      const errCode = typeof frame.code === \"string\" ? frame.code : \"WS_ERROR\";\n",
        "      const errReason = typeof frame.reason === \"string\" ? frame.reason : errCode;\n",
        "      const errIssues = Array.isArray(frame.issues) ? frame.issues : [];\n",
        "      const errId = typeof frame.id === \"string\" ? frame.id : null;\n",
        "      const err = new PactumWsError(errCode, errReason, errIssues, errId);\n",
    ));
    if has_commands {
        out.push_str(concat!(
            "      if (errId !== null) {\n",
            "        const entry = pending.get(errId);\n",
            "        if (entry) {\n",
            "          entry.reject(err);\n",
            "          return;\n",
            "        }\n",
            "      }\n",
        ));
    }
    out.push_str(concat!(
        "      emitError(err);\n",
        "    }\n",
        "  });\n\n",
        "  if (!closed && transport.onClose) {\n",
        "    unsubClose = transport.onClose(handleClosed);\n",
        "  }\n",
        "  if (!closed && transport.onError) {\n",
        "    unsubError = transport.onError(emitError);\n",
        "  }\n",
        "  if (closed) {\n",
        "    detachTransport();\n",
        "  }\n",
    ));

    if has_commands {
        out.push_str(concat!(
            "\n",
            "  const sendEnvelope = (command: unknown, init?: SendOptions): Promise<unknown> => {\n",
            "    if (closed) {\n",
            "      return Promise.reject(new PactumWsError(\"SOCKET_CLOSED\", \"WebSocket transport is closed\"));\n",
            "    }\n",
            "    return new Promise((resolve, reject) => {\n",
            "      const id = init?.id ?? makeId();\n",
            "      if (pending.has(id)) {\n",
            "        reject(new PactumWsError(\"DUPLICATE_REQUEST_ID\", `Request id \"${id}\" is already pending`, [], id));\n",
            "        return;\n",
            "      }\n",
            "      const signal = init?.signal;\n",
            "      if (signal?.aborted) {\n",
            "        reject(new PactumWsError(\"ABORTED\", `Command \"${id}\" was aborted`, [], id));\n",
            "        return;\n",
            "      }\n",
            "      let timer: ReturnType<typeof setTimeout> | undefined;\n",
            "      const cleanup = () => {\n",
            "        if (pending.get(id) === pendingEntry) {\n",
            "          pending.delete(id);\n",
            "        }\n",
            "        if (timer !== undefined) clearTimeout(timer);\n",
            "        if (signal) signal.removeEventListener(\"abort\", onAbort);\n",
            "      };\n",
            "      const pendingEntry = {\n",
            "        resolve: (value: unknown) => {\n",
            "          cleanup();\n",
            "          resolve(value);\n",
            "        },\n",
            "        reject: (err: unknown) => {\n",
            "          cleanup();\n",
            "          reject(err);\n",
            "        },\n",
            "      };\n",
            "      const onAbort = () => {\n",
            "        pendingEntry.reject(new PactumWsError(\"ABORTED\", `Command \"${id}\" was aborted`, [], id));\n",
            "      };\n",
            "      if (signal) {\n",
            "        signal.addEventListener(\"abort\", onAbort, { once: true });\n",
            "      }\n",
            "      const timeoutMs = init?.timeoutMs ?? options.defaultTimeoutMs;\n",
            "      if (timeoutMs !== undefined && Number.isFinite(timeoutMs) && timeoutMs > 0) {\n",
            "        timer = setTimeout(() => {\n",
            "          pendingEntry.reject(new PactumWsError(\"TIMEOUT\", `Command \"${id}\" timed out after ${timeoutMs}ms`, [], id));\n",
            "        }, timeoutMs);\n",
            "      }\n",
            "      pending.set(id, pendingEntry);\n",
            "      try {\n",
            "        const res = transport.send({ id, command }, init);\n",
            "        if (res && typeof (res as Promise<void>).then === \"function\") {\n",
            "          (res as Promise<void>).catch((err) => {\n",
            "            if (pending.get(id) === pendingEntry) {\n",
            "              pendingEntry.reject(err);\n",
            "            }\n",
            "          });\n",
            "        }\n",
            "      } catch (err) {\n",
            "        if (pending.get(id) === pendingEntry) {\n",
            "          pendingEntry.reject(err);\n",
            "        }\n",
            "      }\n",
            "    });\n",
            "  };\n",
        ));
    }

    out.push_str("\n  return {\n");
    if has_commands {
        writeln!(
            out,
            "    async send(command: {cmd_union_ts}, init?: SendOptions): Promise<{reply_union_ts}> {{\n      return (await sendEnvelope(command, init)) as {reply_union_ts};\n    }},"
        )
        .expect("write ws send impl");
    }
    writeln!(
        out,
        "    onEvent(listener: (event: {event_ts}) => void): () => void {{\n      eventListeners.add(listener);\n      return () => {{\n        eventListeners.delete(listener);\n      }};\n    }},"
    )
    .expect("write ws onEvent impl");
    out.push_str(concat!(
        "    onError(listener: (error: unknown) => void): () => void {\n",
        "      errorListeners.add(listener);\n",
        "      return () => {\n",
        "        errorListeners.delete(listener);\n",
        "      };\n",
        "    },\n",
        "    onClose(listener: (reason?: unknown) => void): () => void {\n",
        "      closeListeners.add(listener);\n",
        "      return () => {\n",
        "        closeListeners.delete(listener);\n",
        "      };\n",
        "    },\n",
        "    close(code?: number, reason?: string): void | Promise<void> {\n",
        "      try {\n",
        "        handleClosed(reason);\n",
        "      } finally {\n",
        "        detachTransport();\n",
        "      }\n",
        "      return transport.close ? transport.close(code, reason) : undefined;\n",
        "    },\n",
    ));

    for (entry, method_name) in ws_commands.iter().zip(ws_method_names.iter()) {
        let method_key = format_ts_key(method_name);
        let is_unit_reply = entry.cmd.reply.trim() == "()";
        let reply_ts = if is_unit_reply {
            "void".to_string()
        } else {
            rust_type_to_ts(&entry.cmd.reply)
        };
        let tag_key = format_ts_key(entry.tag);
        let wire_lit = json_literal(&entry.cmd.name);

        let (params_sig, payload_expr) = if entry.cmd.fields.is_empty() {
            let expr = if entry.untagged {
                "null".to_string()
            } else {
                format!("{{ {tag_key}: {wire_lit} }}")
            };
            ("init?: SendOptions".to_string(), expr)
        } else {
            let input_ty = render_inline_object_type(&entry.cmd.fields);
            let default_eq = if fields_all_optional(&entry.cmd.fields, model_map, model_overrides) {
                " = {}"
            } else {
                ""
            };
            let expr = if entry.untagged {
                "input".to_string()
            } else if let Some(content_key) = entry.content {
                let content_prop = format_ts_key(content_key);
                format!("{{ {tag_key}: {wire_lit}, {content_prop}: input }}")
            } else {
                format!("{{ ...input, {tag_key}: {wire_lit} }}")
            };
            (format!("input: {input_ty}{default_eq}, init?: SendOptions"), expr)
        };

        if is_unit_reply {
            writeln!(
                out,
                "    async {method_key}({params_sig}): Promise<void> {{\n      await sendEnvelope({payload_expr}, init);\n    }},"
            )
            .expect("write void ws cmd impl");
        } else {
            writeln!(
                out,
                "    async {method_key}({params_sig}): Promise<{reply_ts}> {{\n      return (await sendEnvelope({payload_expr}, init)) as {reply_ts};\n    }},"
            )
            .expect("write typed ws cmd impl");
        }
    }

    out.push_str("  };\n}\n");
}

fn write_banner(out: &mut String, catalog: &ContractCatalog, custom_header: Option<&str>) {
    match custom_header {
        Some(custom) if !custom.is_empty() => {
            out.push_str(custom.trim_end_matches('\n'));
            out.push_str("\n\n");
        }
        Some(_) => {}
        None => {
            let name = json_literal(&catalog.name);
            writeln!(
                out,
                "// Generated by pactum from {name} v{}.\n// Do not edit by hand.\n",
                catalog.version
            )
            .expect("write header");
        }
    }
}

fn collect_referenced_models<'a>(
    raw_ty: &str,
    existing_names: &BTreeSet<&'a str>,
    out: &mut BTreeSet<&'a str>,
) {
    let mut start: Option<usize> = None;
    for (idx, ch) in raw_ty.char_indices() {
        let is_ident = ch.is_ascii_alphanumeric() || ch == '_';
        match (start, is_ident) {
            (None, true) => start = Some(idx),
            (Some(s), false) => {
                let tok = &raw_ty[s..idx];
                if let Some(&name) = existing_names.get(tok) {
                    out.insert(name);
                }
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        let tok = &raw_ty[s..];
        if let Some(&name) = existing_names.get(tok) {
            out.insert(name);
        }
    }
}

fn parse_client_path_segments(raw_path: &str) -> Vec<PathSegment> {
    if let Ok(segs) = parse_path_template(raw_path) {
        return segs;
    }
    let mut out = Vec::new();
    for part in raw_path.trim_start_matches('/').split('/') {
        if part.is_empty() {
            continue;
        }
        if let Some(inner) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            let trimmed = inner.trim();
            if let Some(name) = trimmed.strip_prefix('*') {
                out.push(PathSegment::Wildcard(name.to_string()));
            } else if let Some(name) = trimmed.strip_suffix("...") {
                out.push(PathSegment::Wildcard(name.to_string()));
            } else {
                out.push(PathSegment::Param(trimmed.to_string()));
            }
        } else if let Some(name) = part.strip_prefix(':') {
            out.push(PathSegment::Param(name.to_string()));
        } else if let Some(name) = part.strip_prefix('*') {
            out.push(PathSegment::Wildcard(name.to_string()));
        } else {
            out.push(PathSegment::Static(part.to_string()));
        }
    }
    out
}

fn split_ident_words(input: &str) -> Vec<String> {
    let chars: Vec<char> = input.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    for (i, &ch) in chars.iter().enumerate() {
        if ch == '_' || ch == '-' || ch == ' ' {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if !cur.is_empty() && ch.is_uppercase() {
            let prev = chars[i - 1];
            let next_is_lower = chars.get(i + 1).is_some_and(|c| c.is_lowercase());
            if prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_is_lower)
            {
                words.push(std::mem::take(&mut cur));
            }
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

fn to_lower_camel_case(input: &str) -> String {
    let words = split_ident_words(input);
    let mut out = String::with_capacity(input.len());
    for (idx, word) in words.into_iter().enumerate() {
        let mut chars = word.chars();
        if idx == 0 {
            for c in chars {
                out.extend(c.to_lowercase());
            }
        } else if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            for c in chars {
                out.extend(c.to_lowercase());
            }
        }
    }
    out
}

fn normalize_ident_key(input: &str) -> String {
    split_ident_words(input)
        .into_iter()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}

fn resolve_client_method_names(ops: &[&OperationSpec]) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let candidates: Vec<String> = ops
        .iter()
        .map(|op| {
            let camel = to_lower_camel_case(&op.name);
            let chosen = if camel.is_empty() {
                op.name.clone()
            } else {
                camel
            };
            *counts.entry(chosen.clone()).or_insert(0) += 1;
            chosen
        })
        .collect();
    ops.iter()
        .zip(candidates)
        .map(|(op, cand)| {
            if counts.get(&cand).copied().unwrap_or(0) > 1 {
                op.name.clone()
            } else {
                cand
            }
        })
        .collect()
}

fn model_all_fields_optional(
    name: &str,
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
    visited: &mut BTreeSet<String>,
) -> bool {
    let short = name.rsplit("::").next().unwrap_or(name);
    let Some(model) = model_map.get(short).copied() else {
        return false;
    };
    if model.kind != ModelKind::Struct
        || model.ts_type.is_some()
        || model_overrides.contains_key(&model.name)
    {
        return false;
    }
    if !visited.insert(model.name.clone()) {
        return true;
    }
    for f in &model.fields {
        if f.flatten {
            if f.ts_type.is_some() {
                visited.remove(&model.name);
                return false;
            }
            if f.optional {
                if !is_flattenable_object_type(&f.type_name, model_map, model_overrides) {
                    visited.remove(&model.name);
                    return false;
                }
                continue;
            }
            let inner = strip_generic_wrapper(
                &f.type_name,
                &["Option", "core::option::Option", "std::option::Option"],
            )
            .unwrap_or(&f.type_name);
            if !model_all_fields_optional(inner, model_map, model_overrides, visited) {
                visited.remove(&model.name);
                return false;
            }
        } else if !f.optional {
            visited.remove(&model.name);
            return false;
        }
    }
    visited.remove(&model.name);
    true
}

fn escape_js_template_literal(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('`', "\\`")
        .replace("${", "\\${")
}

fn collect_model_field_names<'a>(
    ty: &str,
    model_map: &'a BTreeMap<&str, &ModelSchema>,
    visited: &mut BTreeSet<String>,
    out: &mut Vec<&'a str>,
) {
    let short = ty.rsplit("::").next().unwrap_or(ty);
    let Some(model) = model_map.get(short).copied() else {
        return;
    };
    if model.kind != ModelKind::Struct || !visited.insert(model.name.clone()) {
        return;
    }
    for f in &model.fields {
        if f.flatten {
            let inner = strip_generic_wrapper(
                &f.type_name,
                &["Option", "core::option::Option", "std::option::Option"],
            )
            .unwrap_or(&f.type_name);
            collect_model_field_names(inner, model_map, visited, out);
        } else {
            out.push(f.name.as_str());
        }
    }
    visited.remove(&model.name);
}

fn resolve_param_wire_key(
    placeholder: &str,
    path_params_ty: Option<&str>,
    model_map: &BTreeMap<&str, &ModelSchema>,
) -> String {
    if let Some(ty) = path_params_ty {
        let mut visited = BTreeSet::new();
        let mut field_names = Vec::new();
        collect_model_field_names(ty, model_map, &mut visited, &mut field_names);
        if field_names.contains(&placeholder) {
            return placeholder.to_string();
        }
        let target_norm = normalize_ident_key(placeholder);
        let mut matches = field_names
            .into_iter()
            .filter(|name| normalize_ident_key(name) == target_norm);
        if let Some(first) = matches.next() {
            if matches.next().is_none() {
                return first.to_string();
            }
        }
    }
    placeholder.to_string()
}

fn format_ts_prop_access(obj: &str, key: &str) -> String {
    if is_valid_ts_ident(key) {
        format!("{obj}.{key}")
    } else {
        format!("{obj}[{}]", json_literal(key))
    }
}

struct ClientMethodMeta<'a> {
    op: &'a OperationSpec,
    segs: &'a [PathSegment],
    method_key: String,
    method_upper: String,
    status: u16,
    is_unit_response: bool,
    resp_ts: String,
    placeholders: Vec<(&'a str, bool)>,
    input_fields: Vec<(String, bool)>,
    throws_doc: Option<String>,
}

fn build_client_method_meta<'a>(
    op: &'a OperationSpec,
    segs: &'a [PathSegment],
    method_name: &str,
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) -> ClientMethodMeta<'a> {
    let method_upper = op.method.as_deref().unwrap_or("GET").to_ascii_uppercase();
    let status = op.status.unwrap_or(200);
    let is_unit_response = op.response.trim() == "()";
    let resp_ts = if is_unit_response {
        "void".to_string()
    } else {
        rust_type_to_ts(&op.response)
    };
    let method_key = format_ts_key(method_name);

    let placeholders: Vec<(&str, bool)> = segs
        .iter()
        .filter_map(|seg| match seg {
            PathSegment::Static(_) => None,
            PathSegment::Param(n) => Some((n.as_str(), false)),
            PathSegment::Wildcard(n) => Some((n.as_str(), true)),
        })
        .collect();

    let mut input_fields: Vec<(String, bool)> = Vec::new();
    if let Some(p_ty) = op.path_params.as_deref() {
        input_fields.push((format!("params: {}", rust_type_to_ts(p_ty)), false));
    } else if !placeholders.is_empty() {
        let mut seen = BTreeSet::new();
        let mut inline_parts = Vec::new();
        for (name, _) in &placeholders {
            if seen.insert(*name) {
                inline_parts.push(format!("{}: string | number", format_ts_key(name)));
            }
        }
        input_fields.push((format!("params: {{ {} }}", inline_parts.join("; ")), false));
    }
    if let Some(q_ty) = op.query.as_deref() {
        let mut visited = BTreeSet::new();
        let opt = model_all_fields_optional(q_ty, model_map, model_overrides, &mut visited);
        let q_mark = if opt { "?" } else { "" };
        input_fields.push((format!("query{q_mark}: {}", rust_type_to_ts(q_ty)), opt));
    }
    if let Some(h_ty) = op.headers.as_deref() {
        let mut visited = BTreeSet::new();
        let opt = model_all_fields_optional(h_ty, model_map, model_overrides, &mut visited);
        let q_mark = if opt { "?" } else { "" };
        input_fields.push((format!("headers{q_mark}: {}", rust_type_to_ts(h_ty)), opt));
    }
    if let Some(b_ty) = op.body.as_deref() {
        input_fields.push((format!("body: {}", rust_type_to_ts(b_ty)), false));
    }

    let mut error_codes: BTreeSet<u16> = op.errors.iter().copied().collect();
    if op.body.is_some()
        || op.path_params.is_some()
        || op.query.is_some()
        || op.headers.is_some()
    {
        error_codes.insert(422);
    }
    let throws_doc = if error_codes.is_empty() {
        None
    } else {
        let union = error_codes
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(" | ");
        Some(format!("@throws {{PactumHttpError<{union}>}}"))
    };

    ClientMethodMeta {
        op,
        segs,
        method_key,
        method_upper,
        status,
        is_unit_response,
        resp_ts,
        placeholders,
        input_fields,
        throws_doc,
    }
}

fn render_client_method_sig(out: &mut String, meta: &ClientMethodMeta<'_>) {
    write_method_jsdoc(
        out,
        "  ",
        meta.op.doc.as_deref(),
        meta.op.deprecated,
        meta.throws_doc.as_deref(),
    );
    let params_sig = if meta.input_fields.is_empty() {
        "init?: RequestOptions".to_string()
    } else {
        let all_opt = meta.input_fields.iter().all(|(_, opt)| *opt);
        let inner = meta
            .input_fields
            .iter()
            .map(|(decl, _)| decl.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let opt_mark = if all_opt { "?" } else { "" };
        format!("input{opt_mark}: {{ {inner} }}, init?: RequestOptions")
    };
    writeln!(
        out,
        "  {}({params_sig}): Promise<{}>;",
        meta.method_key, meta.resp_ts
    )
    .expect("write client interface method");
}

fn render_client_method_impl(
    out: &mut String,
    meta: &ClientMethodMeta<'_>,
    model_map: &BTreeMap<&str, &ModelSchema>,
) {
    let op = meta.op;
    let op_lit = json_literal(&op.name);
    let method_lit = json_literal(&meta.method_upper);

    let uses_input = !meta.placeholders.is_empty()
        || op.query.is_some()
        || op.headers.is_some()
        || op.body.is_some();
    let input_param_name = if uses_input { "input" } else { "_input" };

    let params_sig = if meta.input_fields.is_empty() {
        "init?: RequestOptions".to_string()
    } else {
        let all_opt = meta.input_fields.iter().all(|(_, opt)| *opt);
        let inner = meta
            .input_fields
            .iter()
            .map(|(decl, _)| decl.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        if all_opt {
            format!("{input_param_name}: {{ {inner} }} = {{}}, init?: RequestOptions")
        } else {
            format!("{input_param_name}: {{ {inner} }}, init?: RequestOptions")
        }
    };

    writeln!(
        out,
        "    async {}({params_sig}): Promise<{}> {{",
        meta.method_key, meta.resp_ts
    )
    .expect("write method sig");

    let path_expr = if meta.segs.is_empty() {
        "\"/\"".to_string()
    } else if meta.placeholders.is_empty() {
        let static_path = format!(
            "/{}",
            meta.segs
                .iter()
                .filter_map(|s| match s {
                    PathSegment::Static(v) => Some(v.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("/")
        );
        json_literal(&static_path)
    } else {
        let mut tpl = String::from("`");
        for seg in meta.segs {
            tpl.push('/');
            match seg {
                PathSegment::Static(s) => tpl.push_str(&escape_js_template_literal(s)),
                PathSegment::Param(name) => {
                    let wire_key =
                        resolve_param_wire_key(name, op.path_params.as_deref(), model_map);
                    let access = format_ts_prop_access("input.params", &wire_key);
                    let name_lit = json_literal(name);
                    write!(tpl, "${{encodePathParam({name_lit}, {access})}}")
                        .expect("write param interp");
                }
                PathSegment::Wildcard(name) => {
                    let wire_key =
                        resolve_param_wire_key(name, op.path_params.as_deref(), model_map);
                    let access = format_ts_prop_access("input.params", &wire_key);
                    let name_lit = json_literal(name);
                    write!(tpl, "${{encodeWildcard({name_lit}, {access})}}")
                        .expect("write wildcard interp");
                }
            }
        }
        tpl.push('`');
        tpl
    };

    if op.headers.is_some() {
        out.push_str(
            "      const headers = normalizeHeaders(input.headers as unknown as Record<string, unknown> | undefined);\n",
        );
    }

    let expects_body = !meta.is_unit_response;
    let mut req_fields: Vec<String> = vec![
        format!("operation: {op_lit}"),
        format!("method: {method_lit}"),
        format!("path: {path_expr}"),
        format!("status: {}", meta.status),
        format!("expectsBody: {expects_body}"),
    ];
    if op.query.is_some() {
        req_fields.push(
            "...(input.query !== undefined ? { query: input.query as unknown as Record<string, unknown> } : {})"
                .to_string(),
        );
    }
    if op.headers.is_some() {
        req_fields.push("...(headers !== undefined ? { headers } : {})".to_string());
    }
    if op.body.is_some() {
        req_fields.push("body: input.body".to_string());
    }
    let req_obj = format!("{{ {} }}", req_fields.join(", "));

    if meta.is_unit_response {
        writeln!(out, "      await transport({req_obj}, init);\n    }},")
            .expect("write void transport call");
    } else {
        writeln!(
            out,
            "      return (await transport({req_obj}, init)) as {};\n    }},",
            meta.resp_ts
        )
        .expect("write typed transport call");
    }
}

fn write_method_jsdoc(
    out: &mut String,
    indent: &str,
    doc: Option<&str>,
    deprecated: bool,
    throws: Option<&str>,
) {
    if doc.is_none() && !deprecated && throws.is_none() {
        return;
    }
    let escaped = doc.map(|d| d.replace("*/", "*\\/"));
    match (escaped.as_deref(), deprecated, throws) {
        (Some(d), false, None) if !d.contains('\n') => {
            writeln!(out, "{indent}/** {d} */").expect("write method jsdoc");
        }
        (None, false, Some(t)) => {
            writeln!(out, "{indent}/** {t} */").expect("write throws jsdoc");
        }
        _ => {
            writeln!(out, "{indent}/**").expect("write method jsdoc start");
            if let Some(d) = escaped.as_deref() {
                for line in d.lines() {
                    if line.is_empty() {
                        writeln!(out, "{indent} *").expect("write method jsdoc blank");
                    } else {
                        writeln!(out, "{indent} * {line}").expect("write method jsdoc line");
                    }
                }
            }
            if deprecated {
                writeln!(out, "{indent} * @deprecated").expect("write method jsdoc deprecated");
            }
            if let Some(t) = throws {
                writeln!(out, "{indent} * {t}").expect("write method jsdoc throws");
            }
            writeln!(out, "{indent} */").expect("write method jsdoc end");
        }
    }
}

#[cfg(test)]
mod tests {
    use pactum_annotations::DescribeModel;
    use pactum_annotations::Model;
    use serde::{Deserialize, Serialize};

    use super::*;

    #[test]
    fn renders_structs_collections_skip_serializing_and_ts_type_override() {
        fn is_false(b: &bool) -> bool {
            !*b
        }

        #[derive(Serialize, Deserialize, Model)]
        #[pactum(ts_type = "number | string")]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum Coord {
            Plain(f64),
            Sealed(String),
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(rename_all = "camelCase")]
        #[allow(dead_code)]
        struct Entry {
            id: String,
            count: Option<i64>,
            coords: Vec<Coord>,
            tags: BTreeSet<String>,
            labels: BTreeMap<String, Vec<i32>>,
            #[serde(default, skip_serializing_if = "is_false")]
            has_sticker: bool,
            #[serde(rename = "kebab-key")]
            kebab_key: Option<String>,
        }

        let catalog = ContractCatalog::new("test-app", "1.2.3")
            .with_models(vec![Coord::model_schema(), Entry::model_schema()]);

        let ts = render_typescript(&catalog).unwrap();
        assert!(ts.contains("// Generated by pactum from \"test-app\" v1.2.3."));
        assert!(ts.contains("export type Coord = number | string;"));
        assert!(ts.contains("id: string;"));
        assert!(ts.contains("count?: number | null;"));
        assert!(ts.contains("coords: Coord[];"));
        assert!(ts.contains("tags: string[];"));
        assert!(ts.contains("labels: Record<string, number[]>;"));
        assert_eq!(rust_type_to_ts("(String, bool)"), "[string, boolean]");
        assert_eq!(rust_type_to_ts("()"), "null");
        assert!(ts.contains("hasSticker?: boolean;"));
        assert!(ts.contains("\"kebab-key\"?: string | null;"));
        assert!(ts.ends_with('\n') && !ts.ends_with("\n\n"));
    }

    #[test]
    fn renders_untagged_external_internal_adjacent_enums_and_commands() {
        #[derive(Serialize, Deserialize, Model)]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum Untagged {
            Plain(f64),
            Sealed(String),
            Pair(String, i32),
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(rename_all = "camelCase")]
        #[allow(dead_code)]
        enum External {
            Ping,
            Count(u32),
            Named { title: String },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "type", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum InternalEvent {
            Connected,
            MessageAdded { id: i64, text: Option<String> },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "kind", content = "data", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum Adjacent {
            Reset,
            Point(f64, f64),
        }

        #[derive(Serialize, Deserialize, Model)]
        struct OkView {
            ok: bool,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "command", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum Cmd {
            #[reply(OkView)]
            Ping,
            #[reply(OkView)]
            #[serde(rename = "note.send", rename_all = "camelCase")]
            SendNote {
                client_id: String,
                silent: Option<bool>,
            },
        }

        let catalog = ContractCatalog::new("enums", "0.1.0")
            .with_operations(vec![
                OperationSpec::new("health", None, "OkView").with_route("GET", "/health", Some(200)),
                OperationSpec::new("internal_job", Some("OkView".into()), "()"),
            ])
            .with_models(vec![
                Untagged::model_schema(),
                External::model_schema(),
                InternalEvent::model_schema(),
                Adjacent::model_schema(),
                OkView::model_schema(),
                Cmd::model_schema(),
            ]);

        let ts = render_typescript(&catalog).unwrap();
        assert!(ts.contains("export type Untagged =\n  | number\n  | string\n  | [string, number]\n;"));
        assert!(ts.contains("\"ping\"\n  | { count: number }"));
        assert!(ts.contains("export type InternalEventType = InternalEvent[\"type\"];"));
        assert!(ts.contains("export type Adjacent =\n  | { kind: \"reset\" }\n  | { kind: \"point\"; data: [number, number] }\n;"));
        assert!(ts.contains("export type AdjacentTag = Adjacent[\"kind\"];"));
        assert!(ts.contains("| { command: \"ping\" }"));
        assert!(ts.contains("command: \"note.send\";"));
        assert!(ts.contains("export type CmdName = Cmd[\"command\"];"));
        assert!(ts.contains("export type CmdReplyMap = {\n  \"ping\": OkView;\n  \"note.send\": OkView;\n};"));
        assert!(ts.contains("export type ContractOperations = {"));
        assert!(ts.contains("body: null;\n    response: OkView;"));
        assert!(ts.contains("body: OkView;\n    response: null;"));
        assert!(ts.contains("export type ContractOperationName = keyof ContractOperations;"));
        assert!(ts.contains("export type ContractEndpointName = \"health\";"));
    }

    #[test]
    fn supports_options_overrides_and_option_vec_arrays() {
        #[derive(Model)]
        struct Boxed {
            items: Vec<Option<String>>,
            raw: Option<String>,
        }

        let catalog =
            ContractCatalog::new("opts", "0.1.0").with_models(vec![Boxed::model_schema()]);
        let mut opts = TypeScriptOptions {
            header: Some("// custom header".into()),
            model_overrides: BTreeMap::new(),
        };
        opts.model_overrides
            .insert("Boxed".into(), "{ custom: true }".into());

        let override_ts = render_typescript_with(&catalog, &opts).unwrap();
        assert!(override_ts.starts_with("// custom header\n\n"));
        assert!(override_ts.contains("export type Boxed = { custom: true };"));

        let default_ts = render_typescript(&catalog).unwrap();
        assert!(default_ts.contains("items: Array<string | null>;"));
        assert!(default_ts.contains("raw?: string | null;"));
    }

    #[test]
    fn renders_null_options_overrides_without_broken_tag_aliases_command_modes_and_generics() {
        #[derive(Serialize, Deserialize, Model)]
        #[pactum(ts_type = "string | number")]
        #[serde(tag = "type", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum CustomEvent {
            Started { id: String },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[pactum(ts_type = "Record<string, unknown>")]
        #[serde(tag = "command", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum CustomCmd {
            #[reply(OkReply)]
            Ping,
            #[reply(OkReply)]
            Save { id: String },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct OkReply {
            ok: bool,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "op", content = "args", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum AdjCmd {
            #[reply(OkReply)]
            Reset,
            #[reply(OkReply)]
            Rename { title: String },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum UntaggedCmd {
            #[reply(OkReply)]
            Unit,
            #[reply(OkReply)]
            Echo { body: String },
        }

        let catalog = ContractCatalog::new("edge", "0.1.0").with_models(vec![
            OkReply::model_schema(),
            CustomEvent::model_schema(),
            CustomCmd::model_schema(),
            AdjCmd::model_schema(),
            UntaggedCmd::model_schema(),
        ]);
        let ts = render_typescript(&catalog).unwrap();
        assert!(ts.contains("export type CustomEvent = string | number;"));
        assert!(!ts.contains("CustomEventType"));
        assert!(ts.contains("export type CustomCmd = Record<string, unknown>;"));
        assert!(ts.contains("export type CustomCmdName = \"ping\" | \"save\";"));
        assert!(!ts.contains("CustomCmd[\"command\"]"));
        assert!(ts.contains(
            "export type AdjCmd =\n  | { op: \"reset\" }\n  | {\n      op: \"rename\";\n      args: {\n        title: string;\n      };\n    }\n;"
        ));
        assert!(ts.contains("export type AdjCmdName = AdjCmd[\"op\"];"));
        assert!(ts.contains(
            "export type UntaggedCmd =\n  | null\n  | {\n      body: string;\n    }\n;"
        ));
        assert!(ts.contains("export type UntaggedCmdName = \"Unit\" | \"Echo\";"));
        assert!(ts.ends_with('\n') && !ts.ends_with("\n\n"));

        assert_eq!(rust_type_to_ts("Option<Option<String>>"), "string | null");
        assert_eq!(
            rust_type_to_ts("BTreeMap<String, Option<i32>>"),
            "Record<string, number | null>"
        );
        assert_eq!(
            rust_type_to_ts("(Option<String>, bool)"),
            "[string | null, boolean]"
        );
        assert_eq!(rust_type_to_ts("Box<crate::Node>"), "Node");
        assert_eq!(rust_type_to_ts("std::sync::Arc<String>"), "string");
        assert_eq!(rust_type_to_ts("std::borrow::Cow<'_, str>"), "string");
        assert_eq!(
            rust_type_to_ts("ClientEnvelope<crate::PeerCommand>"),
            "ClientEnvelope<PeerCommand>"
        );
        assert_eq!(
            rust_type_to_ts("HashMap<String, i32, std::hash::RandomState>"),
            "Record<string, number>"
        );
        assert_eq!(
            rust_type_to_ts("alloc::collections::BTreeMap<String, i32>"),
            "Record<string, number>"
        );
        assert_eq!(rust_type_to_ts("[f64;3]"), "[number, number, number]");
        assert_eq!(rust_type_to_ts("[u8; 32]"), "number[]");
        assert_eq!(rust_type_to_ts("&[u8]"), "number[]");
    }

    #[test]
    fn renders_field_level_ts_type_overrides_on_structs_commands_and_enums() {
        #[derive(Serialize, Deserialize, Model)]
        #[serde(rename_all = "camelCase")]
        #[allow(dead_code)]
        struct FieldOverrideStruct {
            #[pactum(ts_type = "Record<string, unknown>")]
            response: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[pactum(ts_type = "Record<string, unknown> | null")]
            extra: Option<String>,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "command", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum FieldOverrideCmd {
            #[reply(FieldOverrideStruct)]
            Verify {
                #[pactum(ts_type = "Record<string, unknown>")]
                response: String,
            },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "type", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum FieldOverrideEvent {
            AccountSignin {
                #[pactum(ts_type = "Record<string, unknown>")]
                sign_in: String,
            },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum FieldOverrideTuple {
            Raw(#[pactum(ts_type = "Record<string, unknown>")] String),
        }

        let catalog = ContractCatalog::new("field-overrides", "0.1.0").with_models(vec![
            FieldOverrideStruct::model_schema(),
            FieldOverrideCmd::model_schema(),
            FieldOverrideEvent::model_schema(),
            FieldOverrideTuple::model_schema(),
        ]);

        let ts = render_typescript(&catalog).unwrap();
        assert!(ts.contains(
            "export type FieldOverrideStruct = {\n  response: Record<string, unknown>;\n  extra?: Record<string, unknown> | null;\n};"
        ));
        assert!(ts.contains(
            "export type FieldOverrideCmd =\n  | {\n      command: \"verify\";\n      response: Record<string, unknown>;\n    }\n;"
        ));
        assert!(ts.contains(
            "export type FieldOverrideEvent =\n  | {\n      type: \"accountSignin\";\n      sign_in: Record<string, unknown>;\n    }\n;"
        ));
        assert!(ts.contains("export type FieldOverrideTuple =\n  | Record<string, unknown>\n;"));
    }

    #[test]
    fn field_schema_ts_type_skips_none_and_deserializes_legacy_idl() {
        let plain = FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            name: "id".to_string(),
            type_name: "String".to_string(),
            optional: false,
            ts_type: None,
            normalizers: vec![],
            invariants: vec![],
            items: None,
            map_keys: None,
            map_values: None,
        };
        let plain_json = serde_json::to_string(&plain).unwrap();
        assert!(!plain_json.contains("ts_type"));

        let custom = FieldSchema {
            doc: None,
            deprecated: false,
            flatten: false,
            ts_type: Some("Record<string, unknown>".to_string()),
            ..plain
        };
        let custom_json = serde_json::to_string(&custom).unwrap();
        assert!(custom_json.contains("\"ts_type\":\"Record<string, unknown>\""));

        let legacy_json = r#"{"name":"id","type_name":"String","optional":false,"normalizers":[],"invariants":[]}"#;
        let decoded: FieldSchema = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(decoded.ts_type, None);
    }

    #[test]
    fn emits_jsdoc_on_enum_and_command_union_variants() {
        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "event", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum DocEvent {
            /// Fired on startup.
            Started { version: String },
            /// Legacy shutdown event.
            #[pactum(deprecated)]
            Stopped,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct Ack {
            ok: bool,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "command", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum DocCmd {
            /// Ping the host.
            #[reply(Ack)]
            Ping,
            /// Legacy noop command.
            #[pactum(deprecated)]
            #[reply(Ack)]
            Noop,
        }

        let catalog = ContractCatalog::new("doc-variants", "0.1.0")
            .with_models(vec![DocEvent::model_schema(), DocCmd::model_schema(), Ack::model_schema()]);
        let ts = render_typescript(&catalog).unwrap();
        assert!(ts.contains("  /** Fired on startup. */\n  | {\n      event: \"started\";"), "{ts}");
        assert!(
            ts.contains("  /**\n   * Legacy shutdown event.\n   * @deprecated\n   */\n  | { event: \"stopped\" }"),
            "{ts}"
        );
        assert!(ts.contains("  /** Ping the host. */\n  | { command: \"ping\" }"), "{ts}");
        assert!(
            ts.contains("  /**\n   * Legacy noop command.\n   * @deprecated\n   */\n  | { command: \"noop\" }"),
            "{ts}"
        );
    }

    #[test]
    fn renders_typed_fetch_client_inline_and_with_types_import() {
        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct FileParams {
            org_id: String,
            filepath: String,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct OptionalQuery {
            #[serde(default)]
            raw: bool,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct RequiredHeaders {
            #[serde(rename = "x-tenant")]
            x_tenant: String,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct UploadBody {
            content: String,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct FileView {
            path: String,
        }

        let catalog = ContractCatalog::new("files", "0.5.0")
            .with_operations(vec![
                OperationSpec::new("health", None, "FileView")
                    .with_route("GET", "/health", Some(200))
                    .with_doc("Health probe."),
                OperationSpec::new("read_file", None, "FileView")
                    .with_route("GET", "/orgs/{org_id}/files/{*filepath}", Some(200))
                    .with_path_params("FileParams")
                    .with_query("OptionalQuery")
                    .with_errors(vec![404]),
                OperationSpec::new("search_files", None, "Vec<FileView>")
                    .with_route("GET", "/files", Some(200))
                    .with_query("OptionalQuery"),
                OperationSpec::new("upload_file", Some("UploadBody".into()), "FileView")
                    .with_route("POST", "/orgs/{org_id}/files", Some(201))
                    .with_headers("RequiredHeaders")
                    .with_errors(vec![409])
                    .with_deprecated(true),
                OperationSpec::new("delete_file", None, "()")
                    .with_route("DELETE", "/orgs/{org_id}/files/{*filepath}", Some(204))
                    .with_path_params("FileParams")
                    .with_errors(vec![404]),
            ])
            .with_models(vec![
                FileParams::model_schema(),
                OptionalQuery::model_schema(),
                RequiredHeaders::model_schema(),
                UploadBody::model_schema(),
                FileView::model_schema(),
            ]);

        let inline = render_typescript_client(&catalog).unwrap();
        assert!(inline.contains("export class PactumHttpError"), "{inline}");
        assert!(inline.contains("export type PactumRequestOptions = Omit<RequestInit"), "{inline}");
        assert!(inline.contains("export type PactumFetchOptions = {"), "{inline}");
        assert!(inline.contains("  baseUrl: string;"), "{inline}");
        assert!(inline.contains("  requestInit?: Omit<RequestInit"), "{inline}");
        assert!(inline.contains("export type PactumRequest = {"), "{inline}");
        assert!(inline.contains("export type PactumTransport<RequestOptions = PactumRequestOptions> = ("), "{inline}");
        assert!(inline.contains("export function createFetchTransport("), "{inline}");
        assert!(inline.contains("  const fetcher: PactumFetch ="), "{inline}");
        assert!(
            inline.contains("    if (!res.ok) {\n      throw new PactumHttpError"),
            "{inline}"
        );
        assert!(inline.contains("      await res.body?.cancel();\n      return undefined;\n"), "{inline}");
        assert!(inline.contains("function encodePathParam("), "{inline}");
        assert!(inline.contains("function encodeWildcard("), "{inline}");
        assert!(inline.contains("function normalizeHeaders("), "{inline}");
        assert!(inline.contains("function appendQuery("), "{inline}");
        assert!(inline.contains("function applyHeadersInit("), "{inline}");
        assert!(inline.contains("export type ContractClient<RequestOptions = PactumRequestOptions> = {"), "{inline}");
        assert!(inline.contains("  health(init?: RequestOptions): Promise<FileView>;"), "{inline}");
        assert!(
            inline.contains("  readFile(input: { params: FileParams; query?: OptionalQuery }, init?: RequestOptions): Promise<FileView>;"),
            "{inline}"
        );
        assert!(
            inline.contains("  searchFiles(input?: { query?: OptionalQuery }, init?: RequestOptions): Promise<FileView[]>;"),
            "{inline}"
        );
        assert!(
            inline.contains("  uploadFile(input: { params: { org_id: string | number }; headers: RequiredHeaders; body: UploadBody }, init?: RequestOptions): Promise<FileView>;"),
            "{inline}"
        );
        assert!(
            inline.contains("  deleteFile(input: { params: FileParams }, init?: RequestOptions): Promise<void>;"),
            "{inline}"
        );
        assert!(inline.contains("async health(init?: RequestOptions): Promise<FileView>"), "{inline}");
        assert!(
            inline.contains("async searchFiles(input: { query?: OptionalQuery } = {}, init?: RequestOptions): Promise<FileView[]>"),
            "{inline}"
        );
        assert!(
            inline.contains("async deleteFile(input: { params: FileParams }, init?: RequestOptions): Promise<void>"),
            "{inline}"
        );
        assert!(inline.contains("encodePathParam(\"org_id\", input.params.org_id)"), "{inline}");
        assert!(inline.contains("encodeWildcard(\"filepath\", input.params.filepath)"), "{inline}");
        assert!(inline.contains("expectsBody: false"), "{inline}");
        assert!(inline.contains("@throws {PactumHttpError<404 | 422>}"), "{inline}");
        assert!(inline.contains("@deprecated"), "{inline}");
        assert!(
            inline.contains("export function createClient(options: PactumFetchOptions): ContractClient<PactumRequestOptions>;"),
            "{inline}"
        );

        let empty = render_typescript_client(&ContractCatalog::new("empty", "0.1.0")).unwrap();
        assert!(
            empty.contains("export type ContractClient<_RequestOptions = PactumRequestOptions> = Record<string, never>;"),
            "{empty}"
        );
        assert!(
            empty.contains("_options: PactumClientOptions<RequestOptions>,\n): ContractClient<RequestOptions> {\n  return {};\n}"),
            "{empty}"
        );

        let imported = render_typescript_client_with(
            &catalog,
            &TypeScriptClientOptions {
                types_import: Some("./types".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            imported.contains("import type { FileParams, FileView, OptionalQuery, RequiredHeaders, UploadBody } from \"./types\";"),
            "{imported}"
        );
        assert!(!imported.contains("export type FileView = {"));
    }

    #[test]
    fn client_codegen_hardens_paths_collisions_casing_and_strict_types() {
        assert_eq!(to_lower_camel_case("GetUser"), "getUser");
        assert_eq!(to_lower_camel_case("GET_USER"), "getUser");
        assert_eq!(to_lower_camel_case("list_files"), "listFiles");
        assert_eq!(to_lower_camel_case("HTTPServer"), "httpServer");

        #[derive(Serialize, Deserialize, Model)]
        #[serde(rename_all = "kebab-case")]
        #[allow(dead_code)]
        struct OrgPart {
            org_id: String,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct FlattenedParams {
            #[serde(flatten)]
            org: OrgPart,
            filepath: String,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct EmptyParams {}

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct ItemView {
            id: String,
        }

        // Model whose name matches a module path segment (`models`) — must NOT be imported!
        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code, non_camel_case_types)]
        struct models {
            unused: bool,
        }

        let catalog = ContractCatalog::new("edge", "0.1.0")
            .with_operations(vec![
                OperationSpec::new("GET_ITEM", None, "crate::models::ItemView")
                    .with_route("GET", "/orgs/{org_id}/files/{*filepath}", Some(200))
                    .with_path_params("FlattenedParams"),
                OperationSpec::new("ListAll", None, "Vec<ItemView>")
                    .with_route("GET", "/items", Some(200))
                    .with_path_params("EmptyParams"),
            ])
            .with_models(vec![
                OrgPart::model_schema(),
                FlattenedParams::model_schema(),
                EmptyParams::model_schema(),
                ItemView::model_schema(),
                models::model_schema(),
            ]);

        let split = render_typescript_client_with(
            &catalog,
            &TypeScriptClientOptions {
                types_import: Some("./edge-types".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            split.contains("import type { EmptyParams, FlattenedParams, ItemView } from \"./edge-types\";"),
            "{split}"
        );
        assert!(split.contains("async getItem("), "{split}");
        assert!(split.contains("async listAll(_input: { params: EmptyParams }, init?: RequestOptions)"), "{split}");
        assert!(split.contains("encodePathParam(\"org_id\", input.params[\"org-id\"])"), "{split}");
        assert!(split.contains("encodeWildcard(\"filepath\", input.params.filepath)"), "{split}");
        assert!(split.contains("const { headers: _ignoredHeaders, ...perCallInit } = init ?? {};"), "{split}");

        // Reject empty types_import
        let empty_import_err = render_typescript_client_with(
            &catalog,
            &TypeScriptClientOptions {
                types_import: Some("   ".into()),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!(empty_import_err.code(), "INVALID_TYPES_IMPORT");

        // Reject duplicate routed operations
        let dup_catalog = ContractCatalog::new("dup", "0.1.0").with_operations(vec![
            OperationSpec::new("ping", None, "()").with_route("GET", "/a", Some(204)),
            OperationSpec::new("ping", None, "()").with_route("GET", "/b", Some(204)),
        ]);
        let dup_err = render_typescript_client(&dup_catalog).unwrap_err();
        assert_eq!(dup_err.code(), "DUPLICATE_OPERATION");

        // Reject models colliding with client runtime exports
        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct PactumHttpError {
            msg: String,
        }
        let col_catalog = ContractCatalog::new("col", "0.1.0")
            .with_models(vec![PactumHttpError::model_schema()]);
        let col_err = render_typescript_client(&col_catalog).unwrap_err();
        assert_eq!(col_err.code(), "TYPESCRIPT_CLIENT_COLLISION");

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct PactumTransport {
            kind: String,
        }
        let col_transport_catalog = ContractCatalog::new("col2", "0.1.0")
            .with_models(vec![PactumTransport::model_schema()]);
        let col_transport_err = render_typescript_client(&col_transport_catalog).unwrap_err();
        assert_eq!(col_transport_err.code(), "TYPESCRIPT_CLIENT_COLLISION");
    }

    #[test]
    fn renders_transport_agnostic_ws_client_modes_and_collisions() {
        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct Ack {
            ok: bool,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(rename_all = "camelCase")]
        #[allow(dead_code)]
        struct FilterOpts {
            #[serde(default)]
            include_archived: bool,
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "command", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum ChatCmd {
            /// Send a chat message.
            #[reply(Ack)]
            #[serde(rename_all = "camelCase")]
            Send {
                room_id: String,
                body: String,
            },
            /// Close the room session (reserved WS method name -> closeCommand).
            #[reply(Ack)]
            Close,
            /// List messages with all-optional flattened filter.
            #[reply(Ack)]
            List {
                #[serde(flatten)]
                filter: FilterOpts,
            },
        }

        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "type", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum ChatEvent {
            Posted { body: String },
        }

        // 1. WS-only contract: emits WS client WITHOUT HTTP boilerplate
        let ws_only = ContractCatalog::new("chat", "0.5.0")
            .with_events(vec!["posted".into()])
            .with_models(vec![
                ChatCmd::model_schema(),
                ChatEvent::model_schema(),
                FilterOpts::model_schema(),
                Ack::model_schema(),
            ]);
        let ws_ts = render_typescript_client(&ws_only).unwrap();
        assert!(!ws_ts.contains("export function createClient("), "{ws_ts}");
        assert!(!ws_ts.contains("export function createFetchTransport("), "{ws_ts}");
        assert!(ws_ts.contains("export type PactumClientEnvelope<C> = {"), "{ws_ts}");
        assert!(ws_ts.contains("export type PactumServerEnvelope<R, E> ="), "{ws_ts}");
        assert!(ws_ts.contains("export class PactumWsError extends Error"), "{ws_ts}");
        assert!(ws_ts.contains("export type PactumWsTransport<SendOptions = PactumWsSendOptions> = {"), "{ws_ts}");
        assert!(ws_ts.contains("export function createWebSocketTransport("), "{ws_ts}");
        assert!(ws_ts.contains("export type ContractWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions> = {"), "{ws_ts}");
        assert!(ws_ts.contains("  send(command: ChatCmd, init?: SendOptions): Promise<Ack>;"), "{ws_ts}");
        assert!(ws_ts.contains("  onEvent(listener: (event: ChatEvent) => void): () => void;"), "{ws_ts}");
        assert!(ws_ts.contains("  sendCommand(input: { roomId: string; body: string }, init?: SendOptions): Promise<Ack>;"), "{ws_ts}");
        assert!(ws_ts.contains("  closeCommand(init?: SendOptions): Promise<Ack>;"), "{ws_ts}");
        assert!(ws_ts.contains("  list(input?: FilterOpts, init?: SendOptions): Promise<Ack>;"), "{ws_ts}");
        assert!(ws_ts.contains("sendEnvelope({ ...input, command: \"send\" }, init)"), "{ws_ts}");
        assert!(ws_ts.contains("sendEnvelope({ command: \"close\" }, init)"), "{ws_ts}");
        assert!(ws_ts.contains("addEventListener(type: \"open\", listener: (event: unknown) => void): void;"), "{ws_ts}");
        assert!(ws_ts.contains("(globalThis as { WebSocket?: unknown }).WebSocket"), "{ws_ts}");
        assert!(ws_ts.contains("Number.isFinite(timeoutMs) && timeoutMs > 0"), "{ws_ts}");
        assert!(ws_ts.contains("if (pending.get(id) === pendingEntry)"), "{ws_ts}");

        // Model overrides prevent emitting `input?: FilterOpts` / `= {}` when FilterOpts is overridden
        let mut override_opts = TypeScriptClientOptions::default();
        override_opts
            .ts
            .model_overrides
            .insert("FilterOpts".into(), "string".into());
        let overridden_ts = render_typescript_client_with(&ws_only, &override_opts).unwrap();
        assert!(
            overridden_ts.contains("  list(input: FilterOpts, init?: SendOptions): Promise<Ack>;"),
            "{overridden_ts}"
        );

        // 2. Split types_import mode on WS-only contract
        let ws_split = render_typescript_client_with(
            &ws_only,
            &TypeScriptClientOptions {
                types_import: Some("./chat-types".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            ws_split.contains("import type { Ack, ChatCmd, ChatEvent, FilterOpts } from \"./chat-types\";"),
            "{ws_split}"
        );
        assert!(!ws_split.contains("export type Ack = {"));

        // 3. Events-only WS contract omits command `send` and `pending`
        let events_only = ContractCatalog::new("events", "0.5.0")
            .with_events(vec!["posted".into()])
            .with_models(vec![ChatEvent::model_schema()]);
        let ev_ts = render_typescript_client(&events_only).unwrap();
        assert!(ev_ts.contains("export type ContractWsClient<_SendOptions extends PactumWsSendOptions = PactumWsSendOptions> = {"), "{ev_ts}");
        assert!(ev_ts.contains("  onEvent(listener: (event: ChatEvent) => void): () => void;"), "{ev_ts}");
        assert!(!ev_ts.contains("const pending = new Map"), "{ev_ts}");
        assert!(!ev_ts.contains("sendEnvelope"), "{ev_ts}");

        // 4. Adjacently-tagged AND untagged commands (unit + struct) + unit `()` reply
        #[derive(Serialize, Deserialize, Model)]
        #[serde(tag = "op", content = "payload", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum AdjCmd {
            #[reply(Ack)]
            Submit { id: String },
        }
        let mut adj_schema = AdjCmd::model_schema();
        adj_schema.commands[0].reply = "()".to_string();
        let adj_catalog = ContractCatalog::new("adj", "0.1.0")
            .with_models(vec![adj_schema]);
        let adj_ts = render_typescript_client(&adj_catalog).unwrap();
        assert!(adj_ts.contains("  submit(input: { id: string }, init?: SendOptions): Promise<void>;"), "{adj_ts}");
        assert!(adj_ts.contains("await sendEnvelope({ op: \"submit\", payload: input }, init);"), "{adj_ts}");

        #[derive(Serialize, Deserialize, Model)]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum UntaggedCmd {
            #[reply(Ack)]
            RawPayload { text: String },
            #[reply(Ack)]
            Heartbeat,
        }
        let untagged_catalog = ContractCatalog::new("untagged", "0.1.0")
            .with_models(vec![UntaggedCmd::model_schema(), Ack::model_schema()]);
        let untagged_ts = render_typescript_client(&untagged_catalog).unwrap();
        assert!(untagged_ts.contains("sendEnvelope(input, init)"), "{untagged_ts}");
        assert!(untagged_ts.contains("sendEnvelope(null, init)"), "{untagged_ts}");

        // 5. Multiple CommandEnums + synthetic ContractCommand (inline, types_import, collision)
        let multi_cmd = ContractCatalog::new("multi", "0.1.0").with_models(vec![
            ChatCmd::model_schema(),
            UntaggedCmd::model_schema(),
            FilterOpts::model_schema(),
            Ack::model_schema(),
        ]);
        let multi_ts = render_typescript_client(&multi_cmd).unwrap();
        assert!(multi_ts.contains("  send(command: ChatCmd | UntaggedCmd, init?: SendOptions): Promise<Ack>;"), "{multi_ts}");

        let synth_catalog = ContractCatalog::new("synth", "0.1.0")
            .with_commands(vec![CommandSpec {
                name: "ping_now".into(),
                doc: None,
                deprecated: false,
                reply: "Ack".into(),
                fields: vec![],
                invariants: vec![],
            }])
            .with_models(vec![Ack::model_schema()]);
        let synth_split = render_typescript_client_with(
            &synth_catalog,
            &TypeScriptClientOptions {
                types_import: Some("./synth-types".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(synth_split.contains("import type { Ack, ContractCommand } from \"./synth-types\";"), "{synth_split}");

        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct ContractCommand {
            x: u8,
        }
        let synth_col = ContractCatalog::new("synth-col", "0.1.0")
            .with_commands(vec![CommandSpec {
                name: "ping".into(),
                doc: None,
                deprecated: false,
                reply: "()".into(),
                fields: vec![],
                invariants: vec![],
            }])
            .with_models(vec![ContractCommand::model_schema()]);
        assert_eq!(
            render_typescript_client(&synth_col).unwrap_err().code(),
            "TYPESCRIPT_CLIENT_COLLISION"
        );

        // 6. Scoped collision non-interference: HTTP-only contract may define `PactumWsTransport`
        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct PactumWsTransport {
            id: String,
        }
        let http_only_with_ws_name = ContractCatalog::new("http-only", "0.1.0")
            .with_operations(vec![
                OperationSpec::new("get_transport", None, "PactumWsTransport")
                    .with_route("GET", "/t", Some(200)),
            ])
            .with_models(vec![PactumWsTransport::model_schema()]);
        assert!(render_typescript_client(&http_only_with_ws_name).is_ok());

        // WS contract rejects model colliding with PactumWsTransport
        let ws_col_catalog = ContractCatalog::new("ws-col", "0.1.0")
            .with_events(vec!["posted".into()])
            .with_models(vec![ChatEvent::model_schema(), PactumWsTransport::model_schema()]);
        let ws_col_err = render_typescript_client(&ws_col_catalog).unwrap_err();
        assert_eq!(ws_col_err.code(), "TYPESCRIPT_CLIENT_COLLISION");

        // 7. Method name fallback on camelCase collision + duplicate rejection
        let camel_col = ContractCatalog::new("camel-col", "0.1.0").with_commands(vec![
            CommandSpec {
                name: "foo_bar".into(),
                doc: None,
                deprecated: false,
                reply: "()".into(),
                fields: vec![],
                invariants: vec![],
            },
            CommandSpec {
                name: "fooBar".into(),
                doc: None,
                deprecated: false,
                reply: "()".into(),
                fields: vec![],
                invariants: vec![],
            },
        ]);
        let camel_ts = render_typescript_client(&camel_col).unwrap();
        assert!(camel_ts.contains("  foo_bar(init?: SendOptions): Promise<void>;"), "{camel_ts}");
        assert!(camel_ts.contains("  fooBar(init?: SendOptions): Promise<void>;"), "{camel_ts}");

        // 8. Event enum disambiguation: field enum whose variants are a subset of events is excluded
        #[derive(Serialize, Deserialize, Model)]
        #[serde(rename_all = "camelCase")]
        #[allow(dead_code)]
        enum StatusField {
            Posted,
        }
        #[derive(Serialize, Deserialize, Model)]
        #[allow(dead_code)]
        struct ItemWithStatus {
            status: StatusField,
        }
        let disambig_ev = ContractCatalog::new("disambig", "0.1.0")
            .with_events(vec!["posted".into()])
            .with_models(vec![
                ChatEvent::model_schema(),
                StatusField::model_schema(),
                ItemWithStatus::model_schema(),
            ]);
        let disambig_ts = render_typescript_client(&disambig_ev).unwrap();
        assert!(
            disambig_ts.contains("  onEvent(listener: (event: ChatEvent) => void): () => void;"),
            "{disambig_ts}"
        );
        assert!(!disambig_ts.contains("ChatEvent | StatusField"), "{disambig_ts}");

        let dup_cmd_catalog = ContractCatalog::new("dup-cmd", "0.1.0").with_commands(vec![
            CommandSpec {
                name: "ping".into(),
                doc: None,
                deprecated: false,
                reply: "()".into(),
                fields: vec![],
                invariants: vec![],
            },
            CommandSpec {
                name: "ping".into(),
                doc: None,
                deprecated: false,
                reply: "()".into(),
                fields: vec![],
                invariants: vec![],
            },
        ]);
        let dup_cmd_err = render_typescript_client(&dup_cmd_catalog).unwrap_err();
        assert_eq!(dup_cmd_err.code(), "DUPLICATE_COMMAND");
    }
}
