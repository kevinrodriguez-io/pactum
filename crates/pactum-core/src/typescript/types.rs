use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use pactum_annotations::{FieldSchema, ModelKind, ModelSchema, VariantSchema};

use crate::catalog::{ContractCatalog, OperationSpec};
use crate::error::Error;

/// Configuration options for TypeScript declaration rendering.
#[derive(Debug, Clone, Default)]
pub struct TypeScriptOptions {
    /// Custom file header replacing the default generated comment banner.
    pub header: Option<String>,
    /// Per-model TypeScript type overrides keyed by `ModelSchema::name`.
    pub model_overrides: BTreeMap<String, String>,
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
    render_typescript_body(&mut out, catalog, opts);

    while out.ends_with("\n\n") {
        out.pop();
    }

    Ok(out)
}

pub(super) fn render_typescript_body(
    out: &mut String,
    catalog: &ContractCatalog,
    opts: &TypeScriptOptions,
) {
    let existing_names: BTreeSet<&str> = catalog.models.iter().map(|m| m.name.as_str()).collect();
    let mut has_command_enum = false;
    let mut body = String::new();

    for model in &catalog.models {
        write_jsdoc(&mut body, "", model.doc.as_deref(), model.deprecated);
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
            writeln!(body, "export type {} = {override_ty};\n", model.name)
                .expect("write override");
            if model.kind == ModelKind::CommandEnum {
                has_command_enum = true;
                emit_command_companions(&mut body, model, &existing_names, true);
            }
            continue;
        }

        match model.kind {
            ModelKind::Struct => render_struct_model(&mut body, model),
            ModelKind::Newtype => {
                let inner = model
                    .fields
                    .first()
                    .map(field_ts_type)
                    .unwrap_or_else(|| "unknown".to_string());
                writeln!(body, "export type {} = {inner};\n", model.name).expect("write newtype");
            }
            ModelKind::CommandEnum => {
                has_command_enum = true;
                render_command_enum(&mut body, model, &existing_names);
            }
            ModelKind::Enum => render_enum_model(&mut body, model, &existing_names),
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
            render_command_enum(&mut body, &synthetic, &existing_names);
        }
    }

    if !catalog.operations.is_empty() {
        render_operations(&mut body, &catalog.operations, &existing_names);
    }

    if !existing_names.contains("FieldIssue") || !existing_names.contains("CivilDate") {
        let mut builtin_refs = BTreeSet::new();
        collect_referenced_models(
            &body,
            &BTreeSet::from(["FieldIssue", "CivilDate"]),
            &mut builtin_refs,
        );
        if !existing_names.contains("FieldIssue") && builtin_refs.contains("FieldIssue") {
            out.push_str(
                "export type FieldIssue = {\n  field: string;\n  code: string;\n  reason: string;\n};\n\n",
            );
        }
        if !existing_names.contains("CivilDate") && builtin_refs.contains("CivilDate") {
            out.push_str(
                "export type CivilDate = {\n  year: number;\n  month: number;\n  day: number;\n};\n\n",
            );
        }
    }

    out.push_str(&body);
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

pub(super) fn field_ts_type(field: &FieldSchema) -> String {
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
    if ty.contains('|') || ty.contains("=>") {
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

pub(super) fn write_jsdoc(out: &mut String, indent: &str, doc: Option<&str>, deprecated: bool) {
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
        "String" | "str" | "&str" | "char" | "std::string::String" | "alloc::string::String"
        | "IpAddr" | "std::net::IpAddr" | "core::net::IpAddr" | "Ipv4Addr"
        | "std::net::Ipv4Addr" | "core::net::Ipv4Addr" | "Ipv6Addr" | "std::net::Ipv6Addr"
        | "core::net::Ipv6Addr" => "string".to_string(),
        "bool" => "boolean".to_string(),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
        | "u128" | "usize" | "f32" | "f64" | "NonZeroU8" | "NonZeroU16" | "NonZeroU32"
        | "NonZeroU64" | "NonZeroU128" | "NonZeroUsize" | "NonZeroI8" | "NonZeroI16"
        | "NonZeroI32" | "NonZeroI64" | "NonZeroI128" | "NonZeroIsize"
        | "std::num::NonZeroU8" | "std::num::NonZeroU16" | "std::num::NonZeroU32"
        | "std::num::NonZeroU64" | "std::num::NonZeroU128" | "std::num::NonZeroUsize"
        | "std::num::NonZeroI8" | "std::num::NonZeroI16" | "std::num::NonZeroI32"
        | "std::num::NonZeroI64" | "std::num::NonZeroI128" | "std::num::NonZeroIsize"
        | "core::num::NonZeroU8" | "core::num::NonZeroU16" | "core::num::NonZeroU32"
        | "core::num::NonZeroU64" | "core::num::NonZeroU128" | "core::num::NonZeroUsize"
        | "core::num::NonZeroI8" | "core::num::NonZeroI16" | "core::num::NonZeroI32"
        | "core::num::NonZeroI64" | "core::num::NonZeroI128" | "core::num::NonZeroIsize" => {
            "number".to_string()
        }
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
    if inner.contains('|') || inner.contains('&') || inner.contains("=>") || inner.contains(' ') {
        format!("Array<{inner}>")
    } else {
        format!("{inner}[]")
    }
}

pub(super) fn strip_generic_wrapper<'a>(ty: &'a str, names: &[&str]) -> Option<&'a str> {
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

pub(super) fn format_ts_key(key: &str) -> String {
    if is_valid_ts_ident(key) {
        key.to_string()
    } else {
        json_literal(key)
    }
}

pub(super) fn format_ts_obj_key(key: &str) -> String {
    if key == "__proto__" {
        "[\"__proto__\"]".to_string()
    } else {
        format_ts_key(key)
    }
}

pub(super) fn json_literal(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s.replace('"', "\\\"")))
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

pub(super) fn fields_all_optional(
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

pub(super) fn render_inline_object_type(fields: &[FieldSchema]) -> String {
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


pub(super) fn write_banner(out: &mut String, catalog: &ContractCatalog, custom_header: Option<&str>) {
    match custom_header {
        Some(custom) if !custom.is_empty() => {
            out.push_str(custom.trim_end_matches('\n'));
            out.push_str("\n\n");
        }
        Some(_) => {}
        None => {
            let name = json_literal(&catalog.name);
            let version: String = catalog
                .version
                .chars()
                .map(|c| if matches!(c, '\r' | '\n') { ' ' } else { c })
                .collect();
            writeln!(
                out,
                "// Generated by pactum from {name} v{version}.\n// Do not edit by hand.\n",
            )
            .expect("write header");
        }
    }
}

pub(super) fn collect_referenced_models<'a>(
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

pub(super) fn to_lower_camel_case(input: &str) -> String {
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

pub(super) fn normalize_ident_key(input: &str) -> String {
    split_ident_words(input)
        .into_iter()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}


pub(super) fn model_all_fields_optional(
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

pub(super) fn write_method_jsdoc(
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

