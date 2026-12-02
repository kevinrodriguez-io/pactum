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

    let model_map: BTreeMap<&str, &ModelSchema> =
        catalog.models.iter().map(|m| (m.name.as_str(), m)).collect();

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

        let path_params_model = op
            .path_params
            .as_deref()
            .and_then(|name| model_map.get(name).copied());
        let (openapi_path, mut params) =
            openapi_path_and_params(&route.path, path_params_model, &model_map);

        if let Some(query_model) = op.query.as_deref().and_then(|n| model_map.get(n).copied()) {
            for f in expand_model_fields(query_model, &model_map) {
                params.push(param_json(&f, "query", "#/components/schemas/"));
            }
        }
        if let Some(headers_model) = op
            .headers
            .as_deref()
            .and_then(|n| model_map.get(n).copied())
        {
            for f in expand_model_fields(headers_model, &model_map) {
                params.push(param_json(&f, "header", "#/components/schemas/"));
            }
        }

        let mut op_obj = Map::new();
        op_obj.insert("operationId".to_string(), json!(op.name));
        if let Some(doc) = op.doc.as_deref() {
            if let Some(first) = doc.lines().next() {
                op_obj.insert("summary".to_string(), json!(first));
            }
            if doc.lines().count() > 1 {
                op_obj.insert("description".to_string(), json!(doc));
            }
        }
        if op.deprecated {
            op_obj.insert("deprecated".to_string(), json!(true));
        }
        if !params.is_empty() {
            op_obj.insert("parameters".to_string(), Value::Array(params));
        }
        if let Some(body_ty) = &op.body {
            op_obj.insert(
                "requestBody".to_string(),
                json!({
                    "required": true,
                    "content": {
                        "application/json": {
                            "schema": type_to_base_schema(body_ty, "#/components/schemas/")
                        }
                    }
                }),
            );
        }
        let mut responses = Map::new();
        if op.response.trim() == "()" && status_code == "204" {
            responses.insert(
                status_code,
                json!({
                    "description": "No Content"
                }),
            );
        } else {
            responses.insert(
                status_code,
                json!({
                    "description": op.response,
                    "content": {
                        "application/json": {
                            "schema": type_to_base_schema(&op.response, "#/components/schemas/")
                        }
                    }
                }),
            );
        }
        if op.body.is_some()
            || op.path_params.is_some()
            || op.query.is_some()
            || op.headers.is_some()
        {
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
        for &code in &op.errors {
            responses
                .entry(code.to_string())
                .or_insert_with(|| {
                    json!({
                        "description": http_error_description(code),
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/PactumErrorResponse" }
                            }
                        }
                    })
                });
        }
        op_obj.insert("responses".to_string(), Value::Object(responses));

        let entry = paths
            .entry(openapi_path)
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(map) = entry {
            map.insert(method_lower, Value::Object(op_obj));
        }
    }

    ensure_builtin_ref_schemas(&paths, &mut schemas);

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
        let mut input_schema = fields_object_schema(&cmd.fields, &cmd.invariants, "#/$defs/");
        attach_defs_if_referenced(&mut input_schema, &defs);
        let mut tool = json!({
            "name": cmd.name,
            "kind": "command",
            "reply": cmd.reply,
            "input_schema": input_schema,
        });
        annotate(&mut tool, cmd.doc.as_deref(), cmd.deprecated);
        tools.push(tool);
    }
    for op in &catalog.operations {
        let mut input_schema = operation_input_schema(op, &model_map, &defs);
        attach_defs_if_referenced(&mut input_schema, &defs);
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
        let mut tool = Value::Object(tool);
        annotate(&mut tool, op.doc.as_deref(), op.deprecated);
        tools.push(tool);
    }
    serde_json::to_string_pretty(&tools).map_err(|err| Error::Codec {
        reason: err.to_string(),
    })
}

fn value_contains_ref(v: &Value) -> bool {
    match v {
        Value::Object(map) => {
            map.contains_key("$ref") || map.values().any(value_contains_ref)
        }
        Value::Array(arr) => arr.iter().any(value_contains_ref),
        _ => false,
    }
}

fn value_contains_ref_target(v: &Value, suffix: &str) -> bool {
    match v {
        Value::Object(map) => {
            map.get("$ref")
                .and_then(Value::as_str)
                .is_some_and(|r| r.ends_with(suffix))
                || map.values().any(|child| value_contains_ref_target(child, suffix))
        }
        Value::Array(arr) => arr.iter().any(|child| value_contains_ref_target(child, suffix)),
        _ => false,
    }
}

fn attach_defs_if_referenced(input_schema: &mut Value, defs: &Map<String, Value>) {
    if defs.is_empty() || !value_contains_ref(input_schema) {
        return;
    }
    if let Value::Object(ref mut map) = input_schema {
        map.entry("$defs".to_string())
            .or_insert_with(|| Value::Object(defs.clone()));
    }
}

fn param_json(f: &FieldSchema, location: &str, ref_prefix: &str) -> Value {
    let mut param = json!({
        "name": f.name,
        "in": location,
        "required": !f.optional,
        "schema": field_to_non_null_schema(f, ref_prefix),
    });
    if let Value::Object(map) = &mut param {
        if let Some(d) = f.doc.as_deref() {
            map.insert("description".to_string(), json!(d));
        }
        if f.deprecated {
            map.insert("deprecated".to_string(), json!(true));
        }
    }
    param
}

fn http_error_description(code: u16) -> String {
    match code {
        400 => "Bad Request".to_string(),
        401 => "Unauthorized".to_string(),
        403 => "Forbidden".to_string(),
        404 => "Not Found".to_string(),
        409 => "Conflict".to_string(),
        422 => "Validation failed".to_string(),
        429 => "Too Many Requests".to_string(),
        500 => "Internal Server Error".to_string(),
        other => format!("HTTP {other} error"),
    }
}

/// Fields of `model` with `#[serde(flatten)]` members replaced by the fields of the
/// flattened model (cycle-safe). Optional flattened members make their fields optional.
fn expand_model_fields(
    model: &ModelSchema,
    model_map: &BTreeMap<&str, &ModelSchema>,
) -> Vec<FieldSchema> {
    let mut visited = std::collections::BTreeSet::new();
    visited.insert(model.name.clone());
    expand_model_fields_inner(model, model_map, false, &mut visited)
}

fn expand_model_fields_inner(
    model: &ModelSchema,
    model_map: &BTreeMap<&str, &ModelSchema>,
    inherited_optional: bool,
    visited: &mut std::collections::BTreeSet<String>,
) -> Vec<FieldSchema> {
    let mut out = Vec::new();
    for f in &model.fields {
        if f.flatten {
            let inner = unwrap_option(&f.type_name);
            let short = inner.rsplit("::").next().unwrap_or(inner);
            if let Some(target) = model_map.get(short).copied() {
                if target.kind == ModelKind::Struct && visited.insert(target.name.clone()) {
                    out.extend(expand_model_fields_inner(
                        target,
                        model_map,
                        inherited_optional || f.optional,
                        visited,
                    ));
                }
            }
            continue;
        }
        let mut field = f.clone();
        field.optional = field.optional || inherited_optional;
        out.push(field);
    }
    out
}

fn normalize_param_ident(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch != '_' && ch != '-' {
            out.extend(ch.to_lowercase());
        }
    }
    out
}

fn find_path_param_field(
    model: Option<&ModelSchema>,
    model_map: &BTreeMap<&str, &ModelSchema>,
    name: &str,
) -> Option<FieldSchema> {
    let m = model?;
    let expanded = expand_model_fields(m, model_map);
    if let Some(exact) = expanded.iter().find(|f| f.name == name) {
        return Some(exact.clone());
    }
    let target = normalize_param_ident(name);
    let mut matches = expanded
        .into_iter()
        .filter(|f| normalize_param_ident(&f.name) == target);
    let first = matches.next()?;
    if matches.next().is_none() {
        Some(first)
    } else {
        None
    }
}

fn operation_input_schema(
    op: &OperationSpec,
    model_map: &BTreeMap<&str, &ModelSchema>,
    defs: &Map<String, Value>,
) -> Value {
    let has_extra_inputs = op
        .path
        .as_deref()
        .is_some_and(|p| !extract_path_params(p).is_empty())
        || op.query.is_some()
        || op.headers.is_some();
    let mut obj = if let Some(body) = &op.body {
        if let Some(model) = model_map.get(body.as_str()) {
            if model.kind == ModelKind::Struct {
                fields_object_schema(&model.fields, &model.invariants, "#/$defs/")
            } else {
                let inner = model_to_schema(model, "#/$defs/");
                if has_extra_inputs {
                    json!({
                        "type": "object",
                        "properties": { "body": inner },
                        "required": ["body"],
                    })
                } else {
                    inner
                }
            }
        } else if let Some(def) = defs.get(body) {
            def.clone()
        } else {
            let inner = type_to_base_schema(body, "#/$defs/");
            if has_extra_inputs {
                json!({
                    "type": "object",
                    "properties": { "body": inner },
                    "required": ["body"],
                })
            } else {
                inner
            }
        }
    } else {
        json!({ "type": "object", "properties": {}, "required": [] })
    };

    let path_params_model = op
        .path_params
        .as_deref()
        .and_then(|n| model_map.get(n).copied());

    if let Some(path) = &op.path {
        let params = extract_path_params(path);
        if !params.is_empty() {
            if let Value::Object(ref mut map) = obj {
                let mut inserted = Vec::new();
                let props = map
                    .entry("properties")
                    .or_insert_with(|| Value::Object(Map::new()));
                if let Value::Object(ref mut prop_map) = props {
                    for (p, is_wildcard) in &params {
                        if prop_map.contains_key(p.as_str()) {
                            continue;
                        }
                        let mut schema_val = if let Some(f) =
                            find_path_param_field(path_params_model, model_map, p)
                        {
                            field_to_non_null_schema(&f, "#/$defs/")
                        } else {
                            json!({ "type": "string" })
                        };
                        if let Value::Object(ref mut schema) = schema_val {
                            schema.insert("x-pactum-in".to_string(), json!("path"));
                            if *is_wildcard {
                                schema.insert("x-pactum-wildcard".to_string(), json!(true));
                            }
                        }
                        prop_map.insert(p.clone(), schema_val);
                        inserted.push(p.clone());
                    }
                }
                if !inserted.is_empty() {
                    let req = map
                        .entry("required")
                        .or_insert_with(|| Value::Array(Vec::new()));
                    if let Value::Array(ref mut req_arr) = req {
                        for p in inserted {
                            if !req_arr.iter().any(|v| v.as_str() == Some(&p)) {
                                req_arr.push(json!(p));
                            }
                        }
                    }
                }
            }
        }
    }

    for (in_loc, model_name) in [
        ("query", op.query.as_deref()),
        ("header", op.headers.as_deref()),
    ] {
        let Some(model) = model_name.and_then(|n| model_map.get(n).copied()) else {
            continue;
        };
        if let Value::Object(ref mut map) = obj {
            let mut inserted_required = Vec::new();
            let props = map
                .entry("properties")
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(ref mut prop_map) = props {
                for f in &expand_model_fields(model, model_map) {
                    if prop_map.contains_key(&f.name) {
                        continue;
                    }
                    let mut schema_val = field_to_schema(f, "#/$defs/");
                    if let Value::Object(ref mut schema) = schema_val {
                        schema.insert("x-pactum-in".to_string(), json!(in_loc));
                    }
                    prop_map.insert(f.name.clone(), schema_val);
                    if !f.optional {
                        inserted_required.push(f.name.clone());
                    }
                }
            }
            if !inserted_required.is_empty() {
                let req = map
                    .entry("required")
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Value::Array(ref mut req_arr) = req {
                    for name in inserted_required {
                        if !req_arr.iter().any(|v| v.as_str() == Some(&name)) {
                            req_arr.push(json!(name));
                        }
                    }
                }
            }
        }
    }
    obj
}

fn openapi_path_and_params(
    raw_path: &str,
    path_params_model: Option<&ModelSchema>,
    model_map: &BTreeMap<&str, &ModelSchema>,
) -> (String, Vec<Value>) {
    let build_param = |name: &str, is_wildcard: bool| -> Value {
        let field = find_path_param_field(path_params_model, model_map, name);
        let schema = match &field {
            Some(f) => field_to_non_null_schema(f, "#/components/schemas/"),
            None => json!({ "type": "string" }),
        };
        let mut obj = json!({
            "name": name,
            "in": "path",
            "required": true,
            "schema": schema,
        });
        if let Value::Object(ref mut m) = obj {
            if let Some(ref f) = field {
                if let Some(d) = f.doc.as_deref() {
                    m.insert("description".to_string(), json!(d));
                }
                if f.deprecated {
                    m.insert("deprecated".to_string(), json!(true));
                }
            }
            if is_wildcard {
                m.insert("x-pactum-wildcard".to_string(), json!(true));
            }
        }
        obj
    };
    if let Ok(segs) = parse_path_template(raw_path) {
        let openapi_path = render_owned_segments(&segs, PathStyle::Brace);
        let params = segs
            .into_iter()
            .filter_map(|seg| match seg {
                PathSegment::Static(_) => None,
                PathSegment::Param(name) => Some(build_param(&name, false)),
                PathSegment::Wildcard(name) => Some(build_param(&name, true)),
            })
            .collect();
        return (openapi_path, params);
    }

    let params = extract_path_params(raw_path)
        .into_iter()
        .map(|(name, is_wildcard)| build_param(&name, is_wildcard))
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

fn ensure_builtin_ref_schemas(extra_root: &Map<String, Value>, defs: &mut Map<String, Value>) {
    let root_val = Value::Object(extra_root.clone());
    let defs_snapshot = Value::Object(defs.clone());
    if !defs.contains_key("FieldIssue")
        && (value_contains_ref_target(&defs_snapshot, "/FieldIssue")
            || value_contains_ref_target(&root_val, "/FieldIssue"))
    {
        defs.insert(
            "FieldIssue".to_string(),
            json!({
                "type": "object",
                "required": ["field", "code", "reason"],
                "properties": {
                    "field": { "type": "string" },
                    "code": { "type": "string" },
                    "reason": { "type": "string" }
                }
            }),
        );
    }
    if !defs.contains_key("CivilDate")
        && (value_contains_ref_target(&defs_snapshot, "/CivilDate")
            || value_contains_ref_target(&root_val, "/CivilDate"))
    {
        defs.insert(
            "CivilDate".to_string(),
            json!({
                "type": "object",
                "required": ["year", "month", "day"],
                "properties": {
                    "year": { "type": "integer" },
                    "month": { "type": "integer", "minimum": 1, "maximum": 12 },
                    "day": { "type": "integer", "minimum": 1, "maximum": 31 }
                }
            }),
        );
    }
}

fn build_defs(catalog: &ContractCatalog, ref_prefix: &str) -> Map<String, Value> {
    let mut defs = Map::new();
    for model in &catalog.models {
        defs.insert(model.name.clone(), model_to_schema(model, ref_prefix));
    }
    ensure_builtin_ref_schemas(&Map::new(), &mut defs);
    defs
}

fn annotate(value: &mut Value, doc: Option<&str>, deprecated: bool) {
    if let Value::Object(map) = value {
        if let Some(d) = doc {
            map.insert("description".to_string(), json!(d));
        }
        if deprecated {
            map.insert("deprecated".to_string(), json!(true));
        }
    }
}

fn model_to_schema(model: &ModelSchema, ref_prefix: &str) -> Value {
    let mut value = model_to_schema_inner(model, ref_prefix);
    annotate(&mut value, model.doc.as_deref(), model.deprecated);
    value
}

fn model_to_schema_inner(model: &ModelSchema, ref_prefix: &str) -> Value {
    match model.kind {
        ModelKind::Struct => fields_object_schema(&model.fields, &model.invariants, ref_prefix),
        ModelKind::Newtype => {
            let mut value = model
                .fields
                .first()
                .map(|f| field_to_schema(f, ref_prefix))
                .unwrap_or_else(|| json!({}));
            let constraints = constraint_values(&model.invariants);
            if !constraints.is_empty() {
                if let Value::Object(map) = &mut value {
                    map.insert("x-pactum-constraints".to_string(), Value::Array(constraints));
                }
            }
            value
        }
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
                    annotate(&mut obj, c.doc.as_deref(), c.deprecated);
                    obj
                })
                .collect();
            json!({ "oneOf": variants })
        }
        ModelKind::Enum => {
            if model.variants.is_empty() {
                return json!({ "not": {} });
            }
            let variants: Vec<Value> = model
                .variants
                .iter()
                .map(|v| {
                    let mut vs = variant_to_schema(
                        v,
                        model.tag.as_deref(),
                        model.content.as_deref(),
                        model.untagged,
                        ref_prefix,
                    );
                    annotate(&mut vs, v.doc.as_deref(), v.deprecated);
                    vs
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
    let mut flattened: Vec<Value> = Vec::new();
    for f in fields {
        if f.flatten {
            let schema = field_to_non_null_schema(f, ref_prefix);
            if f.optional {
                flattened.push(json!({ "anyOf": [schema, { "type": "object" }] }));
            } else {
                flattened.push(schema);
            }
            continue;
        }
        props.insert(f.name.clone(), field_to_schema(f, ref_prefix));
        if !f.optional {
            required.push(json!(f.name));
        }
    }

    let mut obj = Map::new();
    obj.insert("type".to_string(), json!("object"));
    obj.insert("properties".to_string(), Value::Object(props));
    obj.insert("required".to_string(), Value::Array(required));
    if !flattened.is_empty() {
        obj.insert("allOf".to_string(), Value::Array(flattened));
    }

    let constraints = constraint_values(all_invariants);
    if !constraints.is_empty() {
        obj.insert("x-pactum-constraints".to_string(), Value::Array(constraints));
    }

    Value::Object(obj)
}

fn constraint_values(all_invariants: &[InvariantSpec]) -> Vec<Value> {
    all_invariants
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
        .collect()
}

/// Insert an `anyOf`; when one already exists, conjoin both via `allOf` instead of clobbering.
fn insert_any_of(map: &mut Map<String, Value>, incoming: Value) {
    match map.remove("anyOf") {
        None => {
            map.insert("anyOf".to_string(), incoming);
        }
        Some(prev) => {
            let entry = map
                .entry("allOf".to_string())
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(arr) = entry {
                arr.push(json!({ "anyOf": prev }));
                arr.push(json!({ "anyOf": incoming }));
            }
        }
    }
}

fn merge_existing_keys(target: &mut Map<String, Value>, existing: &Map<String, Value>) {
    for (k, v) in existing {
        if k == "anyOf" && target.contains_key("anyOf") {
            if target.get("anyOf") != Some(v) {
                insert_any_of(target, v.clone());
            }
        } else {
            target.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
}

fn field_to_unannotated_non_null_schema(field: &FieldSchema, ref_prefix: &str) -> Value {
    let inner_ty = unwrap_option(&field.type_name);
    let mut schema = type_to_base_schema(inner_ty, ref_prefix);

    if let Some(items) = &field.items {
        if let Value::Object(ref mut map) = schema {
            let item_schema = field_to_schema(items, ref_prefix);
            if let Value::Object(mut item_map) = item_schema {
                if items.type_name == "item" {
                    if let Some(existing) = map.get("items").and_then(|v| v.as_object()) {
                        merge_existing_keys(&mut item_map, existing);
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
                        merge_existing_keys(&mut val_map, existing);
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
        attach_patterns(map, patterns);
        if !rules_meta.is_empty() {
            map.insert("x-pactum-rules".to_string(), Value::Array(rules_meta));
        }
    }

    schema
}

fn field_to_non_null_schema(field: &FieldSchema, ref_prefix: &str) -> Value {
    let mut schema = field_to_unannotated_non_null_schema(field, ref_prefix);
    annotate(&mut schema, field.doc.as_deref(), field.deprecated);
    schema
}

fn field_to_schema(field: &FieldSchema, ref_prefix: &str) -> Value {
    let inner = field_to_unannotated_non_null_schema(field, ref_prefix);
    let mut schema = if strip_generic(&field.type_name, OPTION_NAMES).is_some()
        && inner.get("type") != Some(&Value::String("null".to_string()))
    {
        json!({ "anyOf": [inner, { "type": "null" }] })
    } else {
        inner
    };
    annotate(&mut schema, field.doc.as_deref(), field.deprecated);
    schema
}

fn attach_patterns(map: &mut Map<String, Value>, patterns: Vec<String>) {
    if patterns.len() == 1 {
        map.insert("pattern".to_string(), json!(patterns[0]));
    } else if patterns.len() > 1 {
        let all_of: Vec<Value> = patterns
            .into_iter()
            .map(|p| json!({ "pattern": p }))
            .collect();
        match map.get_mut("allOf") {
            Some(Value::Array(existing)) => existing.extend(all_of),
            _ => {
                map.insert("allOf".to_string(), Value::Array(all_of));
            }
        }
    }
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
        "ipv4" => {
            map.insert("format".to_string(), json!("ipv4"));
        }
        "ipv6" => {
            map.insert("format".to_string(), json!("ipv6"));
        }
        "ip" => {
            insert_any_of(map, json!([{ "format": "ipv4" }, { "format": "ipv6" }]));
        }
        "hostname" => {
            map.insert("format".to_string(), json!("hostname"));
        }
        "semver" => patterns.push(SEMVER_PATTERN.to_string()),
        "hex" => patterns.push("^[0-9a-fA-F]+$".to_string()),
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
                let mut any_of = Vec::with_capacity(branches.len());
                let mut has_unexpressible_branch = false;
                for branch in branches {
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
                    attach_patterns(&mut b_map, b_patterns);
                    if b_map.is_empty() {
                        has_unexpressible_branch = true;
                        break;
                    }
                    if !b_rules.is_empty() {
                        b_map.insert("x-pactum-rules".to_string(), Value::Array(b_rules));
                    }
                    any_of.push(Value::Object(b_map));
                }
                if has_unexpressible_branch || any_of.is_empty() {
                    rules_meta.push(json!({
                        "code": inv.code,
                        "kind": inv.kind,
                        "detail": inv.detail,
                    }));
                } else {
                    insert_any_of(map, Value::Array(any_of));
                }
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
                attach_patterns(&mut n_map, n_patterns);
                if n_map.is_empty() || !n_rules.is_empty() {
                    rules_meta.push(json!({
                        "code": inv.code,
                        "kind": inv.kind,
                        "detail": inv.detail,
                    }));
                } else {
                    map.insert("not".to_string(), Value::Object(n_map));
                }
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
        _ => {}
    }
}

const SEMVER_PATTERN: &str = "^(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$";

#[derive(Deserialize)]
struct MiniInv {
    code: String,
    kind: String,
    detail: String,
}

fn strip_generic<'a>(ty: &'a str, names: &[&str]) -> Option<&'a str> {
    let ty = ty.trim().trim_start_matches("::");
    for name in names {
        if let Some(rest) = ty.strip_prefix(name) {
            if let Some(inner) = rest.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
                return Some(inner.trim());
            }
        }
    }
    None
}

fn split_top_level_comma(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, ch) in s.char_indices() {
        match ch {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim());
    parts
}

const OPTION_NAMES: &[&str] = &["Option", "std::option::Option", "core::option::Option"];
const BOX_NAMES: &[&str] = &[
    "Box",
    "std::boxed::Box",
    "alloc::boxed::Box",
    "Arc",
    "std::sync::Arc",
    "alloc::sync::Arc",
    "Rc",
    "std::rc::Rc",
    "alloc::rc::Rc",
];
const COW_NAMES: &[&str] = &["Cow", "std::borrow::Cow", "alloc::borrow::Cow"];
const VEC_NAMES: &[&str] = &[
    "Vec",
    "std::vec::Vec",
    "alloc::vec::Vec",
    "VecDeque",
    "std::collections::VecDeque",
    "alloc::collections::VecDeque",
];
const SET_NAMES: &[&str] = &[
    "HashSet",
    "std::collections::HashSet",
    "BTreeSet",
    "std::collections::BTreeSet",
    "alloc::collections::BTreeSet",
    "IndexSet",
    "indexmap::IndexSet",
];
const MAP_NAMES: &[&str] = &[
    "HashMap",
    "std::collections::HashMap",
    "BTreeMap",
    "std::collections::BTreeMap",
    "alloc::collections::BTreeMap",
    "IndexMap",
    "indexmap::IndexMap",
];

fn unwrap_option(ty: &str) -> &str {
    strip_generic(ty, OPTION_NAMES).unwrap_or(ty)
}

fn type_to_base_schema(ty: &str, ref_prefix: &str) -> Value {
    let ty = ty.trim().trim_start_matches("::");
    match ty {
        "()" => json!({ "type": "null" }),
        "char" => json!({ "type": "string", "minLength": 1, "maxLength": 1 }),
        "String" | "str" | "&str" | "std::string::String" | "alloc::string::String" => {
            json!({ "type": "string" })
        }
        "bool" => json!({ "type": "boolean" }),
        "f32" | "f64" => json!({ "type": "number" }),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
        | "u128" | "usize" => json!({ "type": "integer" }),
        "NonZeroU8" | "NonZeroU16" | "NonZeroU32" | "NonZeroU64" | "NonZeroU128"
        | "NonZeroUsize" | "std::num::NonZeroU8" | "std::num::NonZeroU16"
        | "std::num::NonZeroU32" | "std::num::NonZeroU64" | "std::num::NonZeroU128"
        | "std::num::NonZeroUsize" | "core::num::NonZeroU8" | "core::num::NonZeroU16"
        | "core::num::NonZeroU32" | "core::num::NonZeroU64" | "core::num::NonZeroU128"
        | "core::num::NonZeroUsize" => json!({ "type": "integer", "minimum": 1 }),
        "NonZeroI8" | "NonZeroI16" | "NonZeroI32" | "NonZeroI64" | "NonZeroI128"
        | "NonZeroIsize" | "std::num::NonZeroI8" | "std::num::NonZeroI16"
        | "std::num::NonZeroI32" | "std::num::NonZeroI64" | "std::num::NonZeroI128"
        | "std::num::NonZeroIsize" | "core::num::NonZeroI8" | "core::num::NonZeroI16"
        | "core::num::NonZeroI32" | "core::num::NonZeroI64" | "core::num::NonZeroI128"
        | "core::num::NonZeroIsize" => json!({ "type": "integer", "not": { "const": 0 } }),
        "Ipv4Addr" | "std::net::Ipv4Addr" | "core::net::Ipv4Addr" => {
            json!({ "type": "string", "format": "ipv4" })
        }
        "Ipv6Addr" | "std::net::Ipv6Addr" | "core::net::Ipv6Addr" => {
            json!({ "type": "string", "format": "ipv6" })
        }
        "IpAddr" | "std::net::IpAddr" | "core::net::IpAddr" => json!({
            "type": "string",
            "anyOf": [{ "format": "ipv4" }, { "format": "ipv6" }]
        }),
        "item" | "value" | "Value" | "serde_json::Value" => json!({}),
        _ => {
            if let Some(inner) = strip_generic(ty, OPTION_NAMES) {
                return json!({
                    "anyOf": [type_to_base_schema(inner, ref_prefix), { "type": "null" }]
                });
            }
            if let Some(inner) = strip_generic(ty, BOX_NAMES) {
                return type_to_base_schema(inner, ref_prefix);
            }
            if let Some(inner) = strip_generic(ty, COW_NAMES) {
                if let Some(val_ty) = split_top_level_comma(inner)
                    .into_iter()
                    .rfind(|p| !p.is_empty() && !p.starts_with('\''))
                {
                    return type_to_base_schema(val_ty, ref_prefix);
                }
            }
            if let Some(inner) = strip_generic(ty, VEC_NAMES) {
                if let Some(elem_ty) = split_top_level_comma(inner)
                    .into_iter()
                    .find(|p| !p.is_empty())
                {
                    return json!({
                        "type": "array",
                        "items": type_to_base_schema(elem_ty, ref_prefix)
                    });
                }
            }
            if let Some(inner) = strip_generic(ty, SET_NAMES) {
                if let Some(elem_ty) = split_top_level_comma(inner)
                    .into_iter()
                    .find(|p| !p.is_empty())
                {
                    return json!({
                        "type": "array",
                        "uniqueItems": true,
                        "items": type_to_base_schema(elem_ty, ref_prefix)
                    });
                }
            }
            if let Some(inner) = strip_generic(ty, MAP_NAMES) {
                let parts = split_top_level_comma(inner);
                if parts.len() >= 2 {
                    return json!({
                        "type": "object",
                        "additionalProperties": type_to_base_schema(parts[1], ref_prefix)
                    });
                }
            }
            if let Some(inner) = ty.strip_prefix("&[").and_then(|s| s.strip_suffix(']')) {
                return json!({
                    "type": "array",
                    "items": type_to_base_schema(inner, ref_prefix)
                });
            }
            if ty.starts_with('[') && ty.ends_with(']') {
                let inner = ty[1..ty.len() - 1].trim();
                if let Some((elem_raw, len_raw)) = inner.rsplit_once(';') {
                    if let Ok(len) = len_raw.trim().parse::<usize>() {
                        return json!({
                            "type": "array",
                            "items": type_to_base_schema(elem_raw.trim(), ref_prefix),
                            "minItems": len,
                            "maxItems": len,
                        });
                    }
                }
                return json!({
                    "type": "array",
                    "items": type_to_base_schema(inner, ref_prefix)
                });
            }
            if ty.starts_with('(') && ty.ends_with(')') {
                let inner = ty[1..ty.len() - 1].trim();
                if inner.is_empty() {
                    return json!({ "type": "null" });
                }
                let items: Vec<Value> = split_top_level_comma(inner)
                    .into_iter()
                    .filter(|p| !p.is_empty())
                    .map(|p| type_to_base_schema(p, ref_prefix))
                    .collect();
                let count = items.len();
                return json!({
                    "type": "array",
                    "prefixItems": items,
                    "minItems": count,
                    "maxItems": count,
                });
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
    let mut out = String::with_capacity(spec.len());
    for ch in spec.chars() {
        if matches!(ch, '\\' | ']' | '-' | '^') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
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
    #[test]
    fn any_of_collisions_are_conjoined_not_clobbered() {
        let mut map = Map::new();
        insert_any_of(&mut map, json!([{ "type": "string" }, { "type": "null" }]));
        insert_any_of(&mut map, json!([{ "format": "ipv4" }, { "format": "ipv6" }]));
        let all_of = map["allOf"].as_array().unwrap();
        assert_eq!(all_of.len(), 2);
        assert!(map.get("anyOf").is_none());

        let mut target = Map::new();
        target.insert("anyOf".into(), json!([{ "format": "ipv4" }]));
        let mut existing = Map::new();
        existing.insert("anyOf".into(), json!([{ "type": "string" }, { "type": "null" }]));
        existing.insert("type".into(), json!("string"));
        merge_existing_keys(&mut target, &existing);
        assert_eq!(target["type"], "string");
        assert_eq!(target["allOf"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn generic_parsing_handles_leading_colons_and_extra_map_args() {
        let schema = type_to_base_schema("::std::collections::HashMap<String, Vec<i32>, RandomState>", "#/$defs/");
        assert_eq!(schema["additionalProperties"]["type"], "array");
        assert_eq!(unwrap_option("::core::option::Option<String>"), "String");
        let dq = type_to_base_schema("alloc::collections::VecDeque<u8>", "#/$defs/");
        assert_eq!(dq["type"], "array");
    }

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

    #[test]
    fn agent_tools_collision_preserves_optional_body_and_legacy_operation_deserializes() {
        let legacy_json = r#"{
            "name": "legacy",
            "version": "0.1.0",
            "commands": [],
            "operations": [
                { "name": "ping", "response": "OkView", "method": "GET", "path": "/ping", "status": 200 }
            ],
            "events": [],
            "models": []
        }"#;
        let legacy: ContractCatalog = serde_json::from_str(legacy_json).unwrap();
        assert!(legacy.operations[0].path_params.is_none());
        assert!(legacy.operations[0].query.is_none());
        assert!(legacy.operations[0].headers.is_none());
        assert!(legacy.operations[0].errors.is_empty());

        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[allow(dead_code)]
        struct BodyWithLimit {
            limit: Option<u32>,
        }
        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[allow(dead_code)]
        struct QueryWithLimit {
            limit: u32,
            cursor: Option<String>,
        }
        #[derive(serde::Serialize, serde::Deserialize, Model)]
        #[allow(dead_code)]
        struct OkView {
            ok: bool,
        }

        let catalog = ContractCatalog::new("collision", "0.1.0")
            .with_operations(vec![
                OperationSpec::new("search", Some("BodyWithLimit".into()), "OkView")
                    .with_route("POST", "/search", Some(200))
                    .with_query("QueryWithLimit")
                    .with_errors(vec![422]),
                OperationSpec::new("health", None, "OkView")
                    .with_route("GET", "/health", Some(200))
                    .with_errors(vec![422]),
            ])
            .with_models(vec![
                BodyWithLimit::model_schema(),
                QueryWithLimit::model_schema(),
                OkView::model_schema(),
            ]);

        let tools: Value =
            serde_json::from_str(&render_agent_tools_json(&catalog).unwrap()).unwrap();
        let search_req = tools[0]["input_schema"]["required"].as_array().unwrap();
        assert!(
            !search_req.iter().any(|v| v == "limit"),
            "optional body field `limit` must not be forced into required on query collision: {search_req:?}"
        );
        assert!(tools[0]["input_schema"]["properties"]["cursor"]["x-pactum-in"] == "query");

        let oa: Value = serde_json::from_str(&render_openapi_json(&catalog, None).unwrap()).unwrap();
        assert!(oa["paths"]["/health"]["get"]["responses"]["422"].is_object());
    }
}
