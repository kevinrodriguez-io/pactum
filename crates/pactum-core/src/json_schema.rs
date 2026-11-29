use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use pactum_annotations::{FieldSchema, InvariantSpec, ModelKind, ModelSchema, VariantSchema};

use crate::catalog::{ContractCatalog, OperationSpec};
use crate::error::Error;
use crate::path::{parse_path_template, render_owned_segments, PathSegment, PathStyle};

/// Host-supplied or CLI-supplied route override for OpenAPI path binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteBinding {
    pub method: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub status: Option<u16>,
}

/// Render JSON Schema Draft 2020-12 `$defs` for all models and command enums in `catalog`.
pub fn render_json_schema(catalog: &ContractCatalog) -> Result<String, Error> {
    let defs = build_defs(catalog, "#/$defs/");
    let doc = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": catalog.name,
        "x-pactum-version": catalog.version,
        "$defs": defs,
    });
    serde_json::to_string_pretty(&doc).map_err(|err| Error::Codec {
        reason: err.to_string(),
    })
}

/// Render OpenAPI 3.1.0 with `components.schemas` from `catalog` and `paths` from
/// `OperationSpec` route metadata and/or external `route_overrides`.
pub fn render_openapi_json(
    catalog: &ContractCatalog,
    route_overrides: Option<&BTreeMap<String, RouteBinding>>,
) -> Result<String, Error> {
    let mut schemas = build_defs(catalog, "#/components/schemas/");
    schemas.entry("PactumIssue".to_string()).or_insert_with(|| {
        json!({
            "type": "object",
            "required": ["field", "code", "reason"],
            "properties": {
                "field": { "type": "string" },
                "code": { "type": "string" },
                "reason": { "type": "string" }
            }
        })
    });
    schemas.entry("PactumErrorResponse".to_string()).or_insert_with(|| {
        json!({
            "type": "object",
            "required": ["code", "reason"],
            "properties": {
                "code": { "type": "string" },
                "reason": { "type": "string" },
                "issues": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PactumIssue" }
                }
            }
        })
    });

    let mut paths: Map<String, Value> = Map::new();
    for op in &catalog.operations {
        let binding = route_overrides
            .and_then(|m| m.get(&op.name))
            .cloned()
            .or_else(|| {
                Some(RouteBinding {
                    method: op.method.clone()?,
                    path: op.path.clone()?,
                    status: op.status,
                })
            });
        let Some(route) = binding else { continue };
        let method_lower = route.method.to_ascii_lowercase();
        let status_code = route.status.unwrap_or(200).to_string();

        let (openapi_path, path_params) = openapi_path_and_params(&route.path);

        let mut op_obj = Map::new();
        op_obj.insert("operationId".to_string(), json!(op.name));
        if !path_params.is_empty() {
            op_obj.insert("parameters".to_string(), Value::Array(path_params));
        }
        if let Some(body_ty) = &op.body {
            op_obj.insert(
                "requestBody".to_string(),
                json!({
                    "required": true,
                    "content": {
                        "application/json": {
                            "schema": { "$ref": format!("#/components/schemas/{body_ty}") }
                        }
                    }
                }),
            );
        }
        let mut responses = Map::new();
        responses.insert(
            status_code,
            json!({
                "description": op.response,
                "content": {
                    "application/json": {
                        "schema": { "$ref": format!("#/components/schemas/{}", op.response) }
                    }
                }
            }),
        );
        if op.body.is_some() {
            responses.insert(
                "422".to_string(),
                json!({
                    "description": "Validation failed",
                    "content": {
                        "application/json": {
                            "schema": { "$ref": "#/components/schemas/PactumErrorResponse" }
                        }
                    }
                }),
            );
        }
        op_obj.insert("responses".to_string(), Value::Object(responses));

        let entry = paths
            .entry(openapi_path)
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(map) = entry {
            map.insert(method_lower, Value::Object(op_obj));
        }
    }

    let doc = json!({
        "openapi": "3.1.0",
        "info": {
            "title": catalog.name,
            "version": catalog.version,
        },
        "paths": Value::Object(paths),
        "components": {
            "schemas": schemas,
        }
    });
    serde_json::to_string_pretty(&doc).map_err(|err| Error::Codec {
        reason: err.to_string(),
    })
}

/// Render LLM / MCP tool definitions for every command and operation in `catalog`.
pub fn render_agent_tools_json(catalog: &ContractCatalog) -> Result<String, Error> {
    let defs = build_defs(catalog, "#/$defs/");
    let model_map: BTreeMap<&str, &ModelSchema> =
        catalog.models.iter().map(|m| (m.name.as_str(), m)).collect();

    let mut tools = Vec::new();
    for cmd in &catalog.commands {
        let input_schema = fields_object_schema(&cmd.fields, &cmd.invariants, "#/$defs/");
        tools.push(json!({
            "name": cmd.name,
            "kind": "command",
            "reply": cmd.reply,
            "input_schema": input_schema,
        }));
    }
    for op in &catalog.operations {
        let input_schema = operation_input_schema(op, &model_map, &defs);
        let mut tool = Map::new();
        tool.insert("name".to_string(), json!(op.name));
        tool.insert("kind".to_string(), json!("operation"));
        tool.insert("response".to_string(), json!(op.response));
        if let Some(m) = &op.method {
            tool.insert("method".to_string(), json!(m));
        }
        if let Some(p) = &op.path {
            tool.insert("path".to_string(), json!(p));
        }
        tool.insert("input_schema".to_string(), input_schema);
        tools.push(Value::Object(tool));
    }
    serde_json::to_string_pretty(&tools).map_err(|err| Error::Codec {
        reason: err.to_string(),
    })
}

fn operation_input_schema(
    op: &OperationSpec,
    model_map: &BTreeMap<&str, &ModelSchema>,
    defs: &Map<String, Value>,
) -> Value {
    let mut obj = if let Some(body) = &op.body {
        if let Some(model) = model_map.get(body.as_str()) {
            fields_object_schema(&model.fields, &model.invariants, "#/$defs/")
        } else if let Some(def) = defs.get(body) {
            def.clone()
        } else {
            json!({ "type": "object" })
        }
    } else {
        json!({ "type": "object", "properties": {}, "required": [] })
    };

    if let Some(path) = &op.path {
        let params = extract_path_params(path);
        if !params.is_empty() {
            if let Value::Object(ref mut map) = obj {
                let props = map
                    .entry("properties")
                    .or_insert_with(|| Value::Object(Map::new()));
                if let Value::Object(ref mut prop_map) = props {
                    for (p, is_wildcard) in &params {
                        let mut schema = Map::new();
                        schema.insert("type".to_string(), json!("string"));
                        schema.insert("x-pactum-in".to_string(), json!("path"));
                        if *is_wildcard {
                            schema.insert("x-pactum-wildcard".to_string(), json!(true));
                        }
                        prop_map.entry(p.clone()).or_insert(Value::Object(schema));
                    }
                }
                let req = map
                    .entry("required")
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Value::Array(ref mut req_arr) = req {
                    for (p, _) in params {
                        if !req_arr.iter().any(|v| v.as_str() == Some(&p)) {
                            req_arr.push(json!(p));
                        }
                    }
                }
            }
        }
    }
    obj
}

fn openapi_path_and_params(raw_path: &str) -> (String, Vec<Value>) {
    if let Ok(segs) = parse_path_template(raw_path) {
        let openapi_path = render_owned_segments(&segs, PathStyle::Brace);
        let params = segs
            .into_iter()
            .filter_map(|seg| match seg {
                PathSegment::Static(_) => None,
                PathSegment::Param(name) => Some(json!({
                    "name": name,
                    "in": "path",
                    "required": true,
                    "schema": { "type": "string" }
                })),
                PathSegment::Wildcard(name) => Some(json!({
                    "name": name,
                    "in": "path",
                    "required": true,
                    "schema": { "type": "string" },
                    "x-pactum-wildcard": true
                })),
            })
            .collect();
        return (openapi_path, params);
    }

    let params = extract_path_params(raw_path)
        .into_iter()
        .map(|(name, is_wildcard)| {
            let mut obj = json!({
                "name": name,
                "in": "path",
                "required": true,
                "schema": { "type": "string" }
            });
            if is_wildcard {
                if let Value::Object(ref mut m) = obj {
                    m.insert("x-pactum-wildcard".to_string(), json!(true));
                }
            }
            obj
        })
        .collect();
    (raw_path.to_string(), params)
}

fn extract_path_params(path: &str) -> Vec<(String, bool)> {
    if let Ok(segs) = parse_path_template(path) {
        return segs
            .into_iter()
            .filter_map(|seg| match seg {
                PathSegment::Static(_) => None,
                PathSegment::Param(n) => Some((n, false)),
                PathSegment::Wildcard(n) => Some((n, true)),
            })
            .collect();
    }
    let mut out = Vec::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        if let Some(end) = after.find('}') {
            let raw_name = after[..end].trim();
            let (name, is_wildcard) = if let Some(n) = raw_name.strip_prefix('*') {
                (n, true)
            } else {
                (raw_name, false)
            };
            if !name.is_empty() {
                out.push((name.to_string(), is_wildcard));
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    out
}

fn build_defs(catalog: &ContractCatalog, ref_prefix: &str) -> Map<String, Value> {
    let mut defs = Map::new();
    for model in &catalog.models {
        defs.insert(model.name.clone(), model_to_schema(model, ref_prefix));
    }
    defs
}

fn model_to_schema(model: &ModelSchema, ref_prefix: &str) -> Value {
    match model.kind {
        ModelKind::Struct => fields_object_schema(&model.fields, &model.invariants, ref_prefix),
        ModelKind::CommandEnum => {
            let tag = model.tag.as_deref().unwrap_or("command");
            let variants: Vec<Value> = model
                .commands
                .iter()
                .map(|c| {
                    let mut obj = if model.untagged {
                        if c.fields.is_empty() {
                            json!({ "type": "null" })
                        } else {
                            fields_object_schema(&c.fields, &c.invariants, ref_prefix)
                        }
                    } else if let Some(content_key) = model.content.as_deref() {
                        if c.fields.is_empty() {
                            json!({
                                "type": "object",
                                "required": [tag],
                                "properties": {
                                    tag: { "const": c.name }
                                }
                            })
                        } else {
                            let payload =
                                fields_object_schema(&c.fields, &c.invariants, ref_prefix);
                            json!({
                                "type": "object",
                                "required": [tag, content_key],
                                "properties": {
                                    tag: { "const": c.name },
                                    content_key: payload,
                                }
                            })
                        }
                    } else {
                        let mut o = fields_object_schema(&c.fields, &c.invariants, ref_prefix);
                        inject_tag(&mut o, tag, &c.name);
                        o
                    };
                    if let Value::Object(ref mut map) = obj {
                        map.insert("x-pactum-reply".to_string(), json!(c.reply));
                    }
                    obj
                })
                .collect();
            json!({ "oneOf": variants })
        }
        ModelKind::Enum => {
            if model.variants.is_empty() {
                return json!({ "type": "object" });
            }
            let variants: Vec<Value> = model
                .variants
                .iter()
                .map(|v| {
                    variant_to_schema(
                        v,
                        model.tag.as_deref(),
                        model.content.as_deref(),
                        model.untagged,
                        ref_prefix,
                    )
                })
                .collect();
            json!({ "oneOf": variants })
        }
    }
}

fn variant_payload_schema(v: &VariantSchema, ref_prefix: &str) -> Value {
    if v.fields.is_empty() {
        json!({ "type": "null" })
    } else if v.tuple {
        if v.fields.len() == 1 {
            field_to_schema(&v.fields[0], ref_prefix)
        } else {
            let prefix_items: Vec<Value> = v
                .fields
                .iter()
                .map(|f| field_to_schema(f, ref_prefix))
                .collect();
            let count = prefix_items.len();
            json!({
                "type": "array",
                "prefixItems": prefix_items,
                "minItems": count,
                "maxItems": count,
            })
        }
    } else {
        fields_object_schema(&v.fields, &v.invariants, ref_prefix)
    }
}

fn variant_to_schema(
    v: &VariantSchema,
    tag: Option<&str>,
    content: Option<&str>,
    untagged: bool,
    ref_prefix: &str,
) -> Value {
    if untagged {
        return variant_payload_schema(v, ref_prefix);
    }
    if let (Some(tag_key), Some(content_key)) = (tag, content) {
        if v.fields.is_empty() {
            return json!({
                "type": "object",
                "required": [tag_key],
                "properties": {
                    tag_key: { "const": v.name }
                }
            });
        }
        let payload = variant_payload_schema(v, ref_prefix);
        return json!({
            "type": "object",
            "required": [tag_key, content_key],
            "properties": {
                tag_key: { "const": v.name },
                content_key: payload,
            }
        });
    }
    if let Some(tag_key) = tag {
        if v.tuple && !v.fields.is_empty() {
            return json!({
                "allOf": [
                    {
                        "type": "object",
                        "required": [tag_key],
                        "properties": {
                            tag_key: { "const": v.name }
                        }
                    },
                    variant_payload_schema(v, ref_prefix)
                ]
            });
        }
        let mut obj = fields_object_schema(&v.fields, &v.invariants, ref_prefix);
        inject_tag(&mut obj, tag_key, &v.name);
        obj
    } else if v.fields.is_empty() {
        json!({ "const": v.name })
    } else {
        let inner = variant_payload_schema(v, ref_prefix);
        json!({
            "type": "object",
            "required": [v.name],
            "properties": {
                v.name.clone(): inner
            }
        })
    }
}

fn inject_tag(obj: &mut Value, tag_key: &str, variant_name: &str) {
    if let Value::Object(ref mut map) = obj {
        let props = map
            .entry("properties")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(ref mut prop_map) = props {
            prop_map.insert(tag_key.to_string(), json!({ "const": variant_name }));
        }
        let req = map
            .entry("required")
            .or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(ref mut req_arr) = req {
            if !req_arr.iter().any(|v| v.as_str() == Some(tag_key)) {
                req_arr.insert(0, json!(tag_key));
            }
        }
    }
}

fn fields_object_schema(
    fields: &[FieldSchema],
    all_invariants: &[InvariantSpec],
    ref_prefix: &str,
) -> Value {
    let mut props = Map::new();
    let mut required = Vec::new();
    for f in fields {
        props.insert(f.name.clone(), field_to_schema(f, ref_prefix));
        if !f.optional {
            required.push(json!(f.name));
        }
    }

    let mut obj = Map::new();
    obj.insert("type".to_string(), json!("object"));
    obj.insert("properties".to_string(), Value::Object(props));
    obj.insert("required".to_string(), Value::Array(required));

    let constraints: Vec<Value> = all_invariants
        .iter()
        .filter(|i| i.kind == "constraint" || i.kind == "async_constraint")
        .map(|i| {
            let mut m = Map::new();
            m.insert("code".to_string(), json!(i.code));
            m.insert("field".to_string(), json!(i.field));
            m.insert("expr".to_string(), json!(i.detail));
            if i.kind == "async_constraint" {
                m.insert("async".to_string(), json!(true));
            }
            if let Some(scope) = &i.scope {
                m.insert("scope".to_string(), json!(scope));
            }
            Value::Object(m)
        })
        .collect();
    if !constraints.is_empty() {
        obj.insert("x-pactum-constraints".to_string(), Value::Array(constraints));
    }

    Value::Object(obj)
}

fn field_to_schema(field: &FieldSchema, ref_prefix: &str) -> Value {
    let inner_ty = unwrap_option(&field.type_name);
    let mut schema = type_to_base_schema(inner_ty, ref_prefix);

    if let Some(items) = &field.items {
        if let Value::Object(ref mut map) = schema {
            let item_schema = field_to_schema(items, ref_prefix);
            if let Value::Object(mut item_map) = item_schema {
                // Keep outer item type from Vec<Inner> if item type_name was generic "item"
                if items.type_name == "item" {
                    if let Some(existing) = map.get("items").and_then(|v| v.as_object()) {
                        for (k, v) in existing {
                            item_map.entry(k.clone()).or_insert_with(|| v.clone());
                        }
                    }
                }
                map.insert("items".to_string(), Value::Object(item_map));
            }
        }
    }
    if let Some(keys) = &field.map_keys {
        if let Value::Object(ref mut map) = schema {
            map.insert("propertyNames".to_string(), field_to_schema(keys, ref_prefix));
        }
    }
    if let Some(vals) = &field.map_values {
        if let Value::Object(ref mut map) = schema {
            let val_schema = field_to_schema(vals, ref_prefix);
            if let Value::Object(mut val_map) = val_schema {
                if vals.type_name == "value" {
                    if let Some(existing) = map.get("additionalProperties").and_then(|v| v.as_object())
                    {
                        for (k, v) in existing {
                            val_map.entry(k.clone()).or_insert_with(|| v.clone());
                        }
                    }
                }
                map.insert("additionalProperties".to_string(), Value::Object(val_map));
            }
        }
    }

    if let Value::Object(ref mut map) = schema {
        if !field.normalizers.is_empty() {
            map.insert("x-pactum-normalizers".to_string(), json!(field.normalizers));
        }
        let mut patterns = Vec::new();
        let mut rules_meta = Vec::new();
        for inv in &field.invariants {
            apply_invariant(map, inv, &mut patterns, &mut rules_meta);
        }
        if patterns.len() == 1 {
            map.insert("pattern".to_string(), json!(patterns[0]));
        } else if patterns.len() > 1 {
            let all_of: Vec<Value> = patterns.into_iter().map(|p| json!({ "pattern": p })).collect();
            map.insert("allOf".to_string(), Value::Array(all_of));
        }
        if !rules_meta.is_empty() {
            map.insert("x-pactum-rules".to_string(), Value::Array(rules_meta));
        }
    }

    schema
}

fn apply_invariant(
    map: &mut Map<String, Value>,
    inv: &InvariantSpec,
    patterns: &mut Vec<String>,
    rules_meta: &mut Vec<Value>,
) {
    if let Some(scope) = &inv.scope {
        rules_meta.push(json!({
            "code": inv.code,
            "kind": inv.kind,
            "detail": inv.detail,
            "scope": scope
        }));
        return;
    }
    match inv.kind.as_str() {
        "string_min" => {
            if let Some(n) = parse_kv_usize(&inv.detail, "min") {
                map.insert("minLength".to_string(), json!(n));
            }
        }
        "string_max" => {
            if let Some(n) = parse_kv_usize(&inv.detail, "max") {
                map.insert("maxLength".to_string(), json!(n));
            }
        }
        "non_empty" => {
            map.entry("minLength".to_string()).or_insert_with(|| json!(1));
        }
        "ascii" => patterns.push("^[\\x00-\\x7F]*$".to_string()),
        "alphanumeric" => patterns.push("^[A-Za-z0-9]*$".to_string()),
        "digits" => patterns.push("^[0-9]*$".to_string()),
        "slug" => patterns.push("^[a-z0-9]+(?:-[a-z0-9]+)*$".to_string()),
        "charset" => patterns.push(format!("^[{}]*$", escape_char_class(&inv.detail))),
        "starts_with" => patterns.push(format!("^{}", regex_escape(&inv.detail))),
        "ends_with" => patterns.push(format!("{}$", regex_escape(&inv.detail))),
        "one_of" => {
            if let Ok(arr) = serde_json::from_str::<Vec<String>>(&inv.detail) {
                map.insert("enum".to_string(), json!(arr));
            }
        }
        "email" => {
            map.insert("format".to_string(), json!("email"));
        }
        "uuid" => {
            map.insert("format".to_string(), json!("uuid"));
        }
        "url" => {
            map.insert("format".to_string(), json!("uri"));
            patterns.push("^https?://".to_string());
        }
        "https_url" => {
            map.insert("format".to_string(), json!("uri"));
            patterns.push("^https://".to_string());
        }
        "phone" => {
            patterns.push("^\\+[1-9][0-9]{6,14}$".to_string());
        }
        "date" if inv.detail == "ymd" => {
            map.insert("format".to_string(), json!("date"));
        }
        "date" if inv.detail == "rfc3339" => {
            map.insert("format".to_string(), json!("date-time"));
        }
        "number_min" | "timestamp_min" => {
            if let Ok(n) = inv.detail.parse::<serde_json::Number>() {
                map.insert("minimum".to_string(), Value::Number(n));
            }
        }
        "number_max" | "timestamp_max" => {
            if let Ok(n) = inv.detail.parse::<serde_json::Number>() {
                map.insert("maximum".to_string(), Value::Number(n));
            }
        }
        "number_gt" => {
            if let Ok(n) = inv.detail.parse::<serde_json::Number>() {
                map.insert("exclusiveMinimum".to_string(), Value::Number(n));
            }
        }
        "number_lt" => {
            if let Ok(n) = inv.detail.parse::<serde_json::Number>() {
                map.insert("exclusiveMaximum".to_string(), Value::Number(n));
            }
        }
        "number_multiple_of" => {
            if let Ok(n) = inv.detail.parse::<serde_json::Number>() {
                map.insert("multipleOf".to_string(), Value::Number(n));
            }
        }
        "positive" => {
            map.insert("exclusiveMinimum".to_string(), json!(0));
        }
        "non_negative" => {
            map.insert("minimum".to_string(), json!(0));
        }
        "list_min" => {
            if let Ok(n) = inv.detail.parse::<usize>() {
                map.insert("minItems".to_string(), json!(n));
            }
        }
        "list_max" => {
            if let Ok(n) = inv.detail.parse::<usize>() {
                map.insert("maxItems".to_string(), json!(n));
            }
        }
        "list_unique" => {
            map.insert("uniqueItems".to_string(), json!(true));
        }
        "bool" if inv.detail == "is_true" => {
            map.insert("const".to_string(), json!(true));
        }
        "any" => {
            if let Ok(branches) = serde_json::from_str::<Vec<Vec<MiniInv>>>(&inv.detail) {
                let any_of: Vec<Value> = branches
                    .into_iter()
                    .map(|branch| {
                        let mut b_map = Map::new();
                        let mut b_patterns = Vec::new();
                        let mut b_rules = Vec::new();
                        for mi in branch {
                            let spec = InvariantSpec {
                                code: mi.code,
                                field: None,
                                kind: mi.kind,
                                detail: mi.detail,
                                scope: None,
                            };
                            apply_invariant(&mut b_map, &spec, &mut b_patterns, &mut b_rules);
                        }
                        if b_patterns.len() == 1 {
                            b_map.insert("pattern".to_string(), json!(b_patterns[0]));
                        }
                        Value::Object(b_map)
                    })
                    .collect();
                map.insert("anyOf".to_string(), Value::Array(any_of));
            }
        }
        "not" => {
            if let Ok(items) = serde_json::from_str::<Vec<MiniInv>>(&inv.detail) {
                let mut n_map = Map::new();
                let mut n_patterns = Vec::new();
                let mut n_rules = Vec::new();
                for mi in items {
                    let spec = InvariantSpec {
                        code: mi.code,
                        field: None,
                        kind: mi.kind,
                        detail: mi.detail,
                        scope: None,
                    };
                    apply_invariant(&mut n_map, &spec, &mut n_patterns, &mut n_rules);
                }
                if n_patterns.len() == 1 {
                    n_map.insert("pattern".to_string(), json!(n_patterns[0]));
                }
                map.insert("not".to_string(), Value::Object(n_map));
            }
        }
        "rule"
        | "with"
        | "timestamp_after_now"
        | "timestamp_before_now"
        | "async_check"
        | "async_rule" => {
            let mut m = Map::new();
            m.insert("code".to_string(), json!(inv.code));
            m.insert("kind".to_string(), json!(inv.kind));
            m.insert("detail".to_string(), json!(inv.detail));
            if let Some(scope) = &inv.scope {
                m.insert("scope".to_string(), json!(scope));
            }
            rules_meta.push(Value::Object(m));
        }
        _ if inv.scope.is_some() => {
            let mut m = Map::new();
            m.insert("code".to_string(), json!(inv.code));
            m.insert("kind".to_string(), json!(inv.kind));
            m.insert("detail".to_string(), json!(inv.detail));
            if let Some(scope) = &inv.scope {
                m.insert("scope".to_string(), json!(scope));
            }
            rules_meta.push(Value::Object(m));
        }
        _ => {}
    }
}

#[derive(Deserialize)]
struct MiniInv {
    code: String,
    kind: String,
    detail: String,
}

fn unwrap_option(ty: &str) -> &str {
    ty.strip_prefix("Option<")
        .and_then(|s| s.strip_suffix('>'))
        .unwrap_or(ty)
}

fn type_to_base_schema(ty: &str, ref_prefix: &str) -> Value {
    match ty {
        "String" | "str" => json!({ "type": "string" }),
        "bool" => json!({ "type": "boolean" }),
        "f32" | "f64" => json!({ "type": "number" }),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
        | "u128" | "usize" => json!({ "type": "integer" }),
        "item" | "value" => json!({}),
        _ => {
            if let Some(inner) = ty.strip_prefix("Vec<").and_then(|s| s.strip_suffix('>')) {
                return json!({
                    "type": "array",
                    "items": type_to_base_schema(inner, ref_prefix)
                });
            }
            if let Some(inner) = ty
                .strip_prefix("BTreeMap<")
                .or_else(|| ty.strip_prefix("HashMap<"))
                .and_then(|s| s.strip_suffix('>'))
            {
                if let Some((_k, v)) = inner.split_once(',') {
                    return json!({
                        "type": "object",
                        "additionalProperties": type_to_base_schema(v.trim(), ref_prefix)
                    });
                }
            }
            let short = ty.rsplit("::").next().unwrap_or(ty);
            json!({ "$ref": format!("{ref_prefix}{short}") })
        }
    }
}

fn parse_kv_usize(detail: &str, key: &str) -> Option<usize> {
    for part in detail.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            if k == key {
                return v.parse().ok();
            }
        }
    }
    None
}

fn escape_char_class(spec: &str) -> String {
    spec.replace('\\', "\\\\").replace(']', "\\]")
}

fn regex_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if "\\.^$|?*+()[]{}".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use pactum_annotations::DescribeModel;
    use pactum_annotations::Model;

    use super::*;

    #[test]
    fn renders_json_schema_and_openapi_and_agent_tools() {
        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[serde(rename_all = "camelCase")]
        struct CreateItem {
            #[norm(trim, lowercase)]
            #[check(slug, string(min = 2, max = 32))]
            item_slug: String,
            #[check(any(email, phone))]
            contact: String,
            #[check(list(min = 1, unique), each(slug))]
            tags: Vec<String>,
        }

        #[derive(Model)]
        struct ItemView {
            id: String,
        }

        let catalog = ContractCatalog::new("items", "0.1.0")
            .with_operations(vec![
                OperationSpec::new("create_item", Some("CreateItem".into()), "ItemView")
                    .with_route("POST", "/api/orgs/{org_id}/items", Some(201)),
                OperationSpec::new("read_file", None, "ItemView")
                    .with_route("GET", "/files/{*filepath}", Some(200)),
            ])
            .with_models(vec![CreateItem::model_schema(), ItemView::model_schema()]);

        let js: Value = serde_json::from_str(&render_json_schema(&catalog).unwrap()).unwrap();
        let props = &js["$defs"]["CreateItem"]["properties"];
        assert_eq!(props["itemSlug"]["minLength"], 2);
        assert_eq!(props["itemSlug"]["maxLength"], 32);
        assert_eq!(props["itemSlug"]["pattern"], "^[a-z0-9]+(?:-[a-z0-9]+)*$");
        assert!(props["contact"]["anyOf"].is_array());
        assert_eq!(props["tags"]["uniqueItems"], true);
        assert_eq!(props["tags"]["items"]["pattern"], "^[a-z0-9]+(?:-[a-z0-9]+)*$");

        let oa: Value = serde_json::from_str(&render_openapi_json(&catalog, None).unwrap()).unwrap();
        assert_eq!(oa["openapi"], "3.1.0");
        assert_eq!(
            oa["paths"]["/api/orgs/{org_id}/items"]["post"]["operationId"],
            "create_item"
        );
        assert_eq!(
            oa["paths"]["/api/orgs/{org_id}/items"]["post"]["parameters"][0]["name"],
            "org_id"
        );
        assert!(oa["paths"].get("/files/{*filepath}").is_none());
        assert_eq!(
            oa["paths"]["/files/{filepath}"]["get"]["parameters"][0]["name"],
            "filepath"
        );
        assert_eq!(
            oa["paths"]["/files/{filepath}"]["get"]["parameters"][0]["x-pactum-wildcard"],
            true
        );

        let tools: Value =
            serde_json::from_str(&render_agent_tools_json(&catalog).unwrap()).unwrap();
        assert_eq!(tools[0]["name"], "create_item");
        assert!(tools[0]["input_schema"]["properties"]["org_id"].is_object());
    }

    #[test]
    fn renders_untagged_adjacently_tagged_and_tuple_enums() {
        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum Coord {
            Plain(f64),
            Sealed(String),
        }

        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[serde(tag = "kind", content = "data", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum Update {
            Ping,
            Pair(String, i64),
        }

        let catalog = ContractCatalog::new("enums", "0.1.0")
            .with_models(vec![Coord::model_schema(), Update::model_schema()]);

        let js: Value = serde_json::from_str(&render_json_schema(&catalog).unwrap()).unwrap();
        assert_eq!(js["$defs"]["Coord"]["oneOf"][0]["type"], "number");
        assert_eq!(js["$defs"]["Coord"]["oneOf"][1]["type"], "string");
        assert_eq!(
            js["$defs"]["Update"]["oneOf"][0]["properties"]["kind"]["const"],
            "ping"
        );
        assert_eq!(
            js["$defs"]["Update"]["oneOf"][1]["properties"]["data"]["type"],
            "array"
        );
        assert_eq!(
            js["$defs"]["Update"]["oneOf"][1]["properties"]["data"]["minItems"],
            2
        );
    }

    #[test]
    fn renders_adjacently_tagged_and_untagged_command_enums() {
        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[allow(dead_code)]
        struct OkReply {
            ok: bool,
        }

        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[serde(tag = "op", content = "args", rename_all = "camelCase")]
        #[allow(dead_code)]
        enum AdjCmd {
            #[reply(OkReply)]
            Reset,
            #[reply(OkReply)]
            Rename { title: String },
        }

        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[serde(untagged)]
        #[allow(dead_code)]
        enum UntaggedCmd {
            #[reply(OkReply)]
            Unit,
            #[reply(OkReply)]
            Echo { body: String },
        }

        let catalog = ContractCatalog::new("cmds", "0.1.0").with_models(vec![
            OkReply::model_schema(),
            AdjCmd::model_schema(),
            UntaggedCmd::model_schema(),
        ]);

        let js: Value = serde_json::from_str(&render_json_schema(&catalog).unwrap()).unwrap();
        assert_eq!(js["$defs"]["AdjCmd"]["oneOf"][0]["properties"]["op"]["const"], "reset");
        assert_eq!(js["$defs"]["AdjCmd"]["oneOf"][0]["x-pactum-reply"], "OkReply");
        assert_eq!(js["$defs"]["AdjCmd"]["oneOf"][1]["required"], json!(["op", "args"]));
        assert_eq!(
            js["$defs"]["AdjCmd"]["oneOf"][1]["properties"]["args"]["properties"]["title"]["type"],
            "string"
        );
        assert_eq!(js["$defs"]["AdjCmd"]["oneOf"][1]["x-pactum-reply"], "OkReply");
        assert_eq!(js["$defs"]["UntaggedCmd"]["oneOf"][0]["type"], "null");
        assert_eq!(js["$defs"]["UntaggedCmd"]["oneOf"][0]["x-pactum-reply"], "OkReply");
        assert_eq!(
            js["$defs"]["UntaggedCmd"]["oneOf"][1]["properties"]["body"]["type"],
            "string"
        );
        assert!(js["$defs"]["UntaggedCmd"]["oneOf"][1]["properties"].get("command").is_none());
    }
}
