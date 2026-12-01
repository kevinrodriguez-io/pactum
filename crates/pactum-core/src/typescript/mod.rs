mod http;
#[cfg(test)]
mod tests;
mod types;
mod ws;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use pactum_annotations::ModelSchema;

use crate::catalog::{ContractCatalog, OperationSpec};
use crate::error::Error;

pub use types::{
    render_typescript, render_typescript_with, rust_type_to_ts, TypeScriptOptions,
};

const SHARED_TS: &str = include_str!("templates/shared.ts");

const RESERVED_SHARED_CLIENT_EXPORTS: &[&str] = &["PactumFieldIssue", "PactumErrorBody"];

/// Configuration options for transport-agnostic typed TypeScript HTTP & WebSocket client rendering.
#[derive(Debug, Clone, Default)]
pub struct TypeScriptClientOptions {
    /// Underlying type declaration options (used for the banner and when `types_import` is `None`).
    pub ts: TypeScriptOptions,
    /// Optional module specifier (e.g. `"./types"`) to `import type { ... }` from instead of
    /// inlining all contract type declarations into the client file.
    pub types_import: Option<String>,
}

/// Render a zero-dependency, transport-agnostic typed TypeScript client for routed HTTP operations
/// and/or WebSocket commands and events in `catalog`, inlining all contract type declarations.
pub fn render_typescript_client(catalog: &ContractCatalog) -> Result<String, Error> {
    render_typescript_client_with(catalog, &TypeScriptClientOptions::default())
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

    let ws_surface = ws::discover_ws_surface(catalog, &existing_names)?;
    let has_ws = ws_surface.has_ws();
    let has_http = !routed_ops.is_empty() || !has_ws;

    check_reserved_collisions(&existing_names, RESERVED_SHARED_CLIENT_EXPORTS)?;
    if has_http {
        check_reserved_collisions(&existing_names, http::RESERVED_HTTP_CLIENT_EXPORTS)?;
    }
    if has_ws {
        check_reserved_collisions(&existing_names, ws::RESERVED_WS_CLIENT_EXPORTS)?;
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

    let ws_method_names = ws::resolve_ws_method_names(&ws_surface.commands)?;

    let mut out = String::new();
    if let Some(import_spec) = import_spec {
        types::write_banner(&mut out, catalog, opts.ts.header.as_deref());
        let mut available_imports: BTreeSet<&str> = existing_names.clone();
        if let Some(ref synth) = ws_surface.synthetic_cmd_model {
            if !existing_names.contains(synth.name.as_str()) {
                available_imports.insert(synth.name.as_str());
            }
        }
        let mut imported: BTreeSet<&str> = BTreeSet::new();
        for op in &routed_ops {
            if op.response.trim() != "()" {
                let ts = rust_type_to_ts(&op.response);
                types::collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(b) = op.body.as_deref() {
                let ts = rust_type_to_ts(b);
                types::collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(p) = op.path_params.as_deref() {
                let ts = rust_type_to_ts(p);
                types::collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(q) = op.query.as_deref() {
                let ts = rust_type_to_ts(q);
                types::collect_referenced_models(&ts, &available_imports, &mut imported);
            }
            if let Some(h) = op.headers.as_deref() {
                let ts = rust_type_to_ts(h);
                types::collect_referenced_models(&ts, &available_imports, &mut imported);
            }
        }
        if has_ws {
            ws_surface.collect_imports(&available_imports, &mut imported);
        }
        if !imported.is_empty() {
            let names: Vec<&str> = imported.into_iter().collect();
            let spec_lit = types::json_literal(import_spec);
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

    push_template(&mut out, SHARED_TS);

    if has_http {
        http::render_http_client_section(
            &mut out,
            &routed_ops,
            &model_map,
            &opts.ts.model_overrides,
        );
    }

    if has_ws {
        if has_http && !out.ends_with("\n\n") {
            out.push('\n');
        }
        ws::render_ws_client_section(
            &mut out,
            &ws_surface,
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

pub(crate) fn push_template(out: &mut String, tpl: &str) {
    out.push_str(tpl.trim_end_matches('\n'));
    out.push_str("\n\n");
}

fn check_reserved_collisions(
    existing_names: &BTreeSet<&str>,
    reserved: &[&str],
) -> Result<(), Error> {
    for &name in reserved {
        if existing_names.contains(name) {
            return Err(Error::invalid(
                "TYPESCRIPT_CLIENT_COLLISION",
                format!(
                    "model `{name}` collides with generated TypeScript client export `{name}`"
                ),
            ));
        }
    }
    Ok(())
}
