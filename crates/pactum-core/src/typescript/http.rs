use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use pactum_annotations::ModelSchema;

use crate::catalog::OperationSpec;
use crate::path::{parse_path_template, PathSegment};

use super::types::{
    format_ts_key, format_ts_obj_key, json_literal, model_all_fields_optional, normalize_ident_key,
    rust_type_to_ts, strip_generic_wrapper, to_lower_camel_case, write_method_jsdoc,
};

const RESERVED_HTTP_CLIENT_METHODS: &[&str] = &["then"];

pub(super) const RESERVED_HTTP_CLIENT_EXPORTS: &[&str] = &[
    "PactumFetch",
    "PactumRequestOptions",
    "PactumFetchOptions",
    "PactumRequest",
    "PactumTransport",
    "PactumClientOptions",
    "PactumHttpError",
    "CONTRACT_ROUTES",
    "ContractRouteName",
    "ContractClient",
    "createFetchTransport",
    "createClient",
];

pub(super) fn render_http_client_section(
    out: &mut String,
    routed_ops: &[&OperationSpec],
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) {
    if routed_ops.is_empty() {
        out.push_str("export const CONTRACT_ROUTES = {} as const;\n\n");
    } else {
        out.push_str("export const CONTRACT_ROUTES = {\n");
        for op in routed_ops {
            let key = format_ts_obj_key(&op.name);
            let method = json_literal(&op.method.as_deref().unwrap_or("GET").to_ascii_uppercase());
            let path = json_literal(op.path.as_deref().unwrap_or("/"));
            let status = op.status.unwrap_or(200);
            writeln!(
                out,
                "  {key}: {{ method: {method}, path: {path}, status: {status} }},"
            )
            .expect("write route entry");
        }
        out.push_str("} as const;\n\n");
    }

    out.push_str("export type ContractRouteName = keyof typeof CONTRACT_ROUTES;\n\n");

    let parsed_paths: Vec<Vec<PathSegment>> = routed_ops
        .iter()
        .map(|op| parse_client_path_segments(op.path.as_deref().unwrap_or("/")))
        .collect();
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
        out.push_str(
            "export function createClient<RequestOptions = PactumRequestOptions>(\n  options: PactumClientOptions<RequestOptions, ContractRouteName>,\n): ContractClient<RequestOptions> {\n  return bindHttpClient<RequestOptions, ContractRouteName, ContractClient<RequestOptions>>(options, {});\n}\n",
        );
        return;
    }

    out.push_str("export type ContractClient<RequestOptions = PactumRequestOptions> = {\n");
    for meta in &methods {
        render_client_method_sig(out, meta);
    }
    out.push_str("};\n\n");

    out.push_str("const __PACTUM_HTTP_METHODS = {\n");
    for meta in &methods {
        render_client_method_spec(out, meta, model_map);
    }
    out.push_str("} as const;\n\n");

    out.push_str(
        "export function createClient<RequestOptions = PactumRequestOptions>(\n  options: PactumClientOptions<RequestOptions, ContractRouteName>,\n): ContractClient<RequestOptions> {\n  return bindHttpClient<RequestOptions, ContractRouteName, ContractClient<RequestOptions>>(options, __PACTUM_HTTP_METHODS);\n}\n",
    );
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
            } else if let Some(name) = trimmed.strip_suffix(":path") {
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

fn resolve_client_method_names(ops: &[&OperationSpec]) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let candidates: Vec<String> = ops
        .iter()
        .map(|op| {
            let camel = to_lower_camel_case(&op.name);
            let base = if camel.is_empty() {
                op.name.clone()
            } else {
                camel
            };
            let chosen = if RESERVED_HTTP_CLIENT_METHODS.contains(&base.as_str()) {
                format!("{base}Op")
            } else {
                base
            };
            *counts.entry(chosen.clone()).or_insert(0) += 1;
            chosen
        })
        .collect();
    ops.iter()
        .zip(candidates)
        .map(|(op, cand)| {
            let mut resolved = if counts.get(&cand).copied().unwrap_or(0) > 1 {
                op.name.clone()
            } else {
                cand
            };
            if RESERVED_HTTP_CLIENT_METHODS.contains(&resolved.as_str()) {
                resolved = format!("{resolved}Op");
            }
            resolved
        })
        .collect()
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
    if model.kind != pactum_annotations::ModelKind::Struct || !visited.insert(model.name.clone()) {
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

struct ClientMethodMeta<'a> {
    op: &'a OperationSpec,
    segs: &'a [PathSegment],
    method_key: String,
    obj_key: String,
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
    let obj_key = format_ts_obj_key(method_name);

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
        obj_key,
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

fn render_client_method_spec(
    out: &mut String,
    meta: &ClientMethodMeta<'_>,
    model_map: &BTreeMap<&str, &ModelSchema>,
) {
    let op = meta.op;
    let op_lit = json_literal(&op.name);
    let method_lit = json_literal(&meta.method_upper);
    let path_lit = if meta.segs.is_empty() {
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
        json_literal(op.path.as_deref().unwrap_or("/"))
    };

    let mut fields: Vec<String> = vec![
        format!("operation: {op_lit}"),
        format!("method: {method_lit}"),
        format!("path: {path_lit}"),
        format!("status: {}", meta.status),
        format!("expectsBody: {}", !meta.is_unit_response),
        format!("hasInput: {}", !meta.input_fields.is_empty()),
    ];

    if !meta.placeholders.is_empty() {
        let seg_items: Vec<String> = meta
            .segs
            .iter()
            .map(|seg| match seg {
                PathSegment::Static(s) => {
                    format!("{{ kind: \"static\", value: {} }}", json_literal(s))
                }
                PathSegment::Param(name) => {
                    let wire_key =
                        resolve_param_wire_key(name, op.path_params.as_deref(), model_map);
                    format!(
                        "{{ kind: \"param\", name: {}, key: {} }}",
                        json_literal(name),
                        json_literal(&wire_key)
                    )
                }
                PathSegment::Wildcard(name) => {
                    let wire_key =
                        resolve_param_wire_key(name, op.path_params.as_deref(), model_map);
                    format!(
                        "{{ kind: \"wildcard\", name: {}, key: {} }}",
                        json_literal(name),
                        json_literal(&wire_key)
                    )
                }
            })
            .collect();
        fields.push(format!("segments: [{}]", seg_items.join(", ")));
    }
    if op.query.is_some() {
        fields.push("hasQuery: true".to_string());
    }
    if op.headers.is_some() {
        fields.push("hasHeaders: true".to_string());
    }
    if op.body.is_some() {
        fields.push("hasBody: true".to_string());
    }

    writeln!(out, "  {}: {{ {} }},", meta.obj_key, fields.join(", "))
        .expect("write http method spec");
}
