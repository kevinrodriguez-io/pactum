use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use pactum_annotations::{CommandSpec, ModelKind, ModelSchema};

use crate::catalog::ContractCatalog;
use crate::error::Error;

use super::types::{
    collect_referenced_models, field_ts_type, fields_all_optional, format_ts_key,
    format_ts_obj_key, json_literal, render_inline_object_type, rust_type_to_ts,
    to_lower_camel_case, write_jsdoc,
};

pub(super) const RESERVED_WS_CLIENT_EXPORTS: &[&str] = &[
    "PactumClientEnvelope",
    "PactumServerEnvelope",
    "PactumWsError",
    "PactumWsWirePayload",
    "PactumWsSocketLike",
    "PactumWsSendOptions",
    "PactumWsTransport",
    "PactumWebSocketOptions",
    "PactumWsBaseClient",
    "PactumWsClientOptions",
    "ContractWsClient",
    "createWebSocketTransport",
    "createWsClient",
];

const RESERVED_WS_CLIENT_METHODS: &[&str] =
    &["send", "onEvent", "onError", "onClose", "close", "then"];

pub(super) struct WsCommandEntry {
    pub(super) cmd: CommandSpec,
    pub(super) tag: String,
    pub(super) content: Option<String>,
    pub(super) untagged: bool,
}

pub(super) struct WsSurface<'a> {
    pub(super) synthetic_cmd_model: Option<ModelSchema>,
    pub(super) command_enum_names: Vec<String>,
    pub(super) event_enum_names: Vec<&'a str>,
    pub(super) has_events: bool,
    pub(super) has_uncovered_events: bool,
    pub(super) commands: Vec<WsCommandEntry>,
}

impl WsSurface<'_> {
    pub(super) fn has_ws(&self) -> bool {
        !self.commands.is_empty() || self.has_events
    }

    pub(super) fn collect_imports<'a>(
        &self,
        available_imports: &BTreeSet<&'a str>,
        imported: &mut BTreeSet<&'a str>,
    ) {
        if !self.commands.is_empty() {
            for name in &self.command_enum_names {
                if let Some(&n) = available_imports.get(name.as_str()) {
                    imported.insert(n);
                }
            }
            for entry in &self.commands {
                if entry.cmd.reply.trim() != "()" {
                    let ts = rust_type_to_ts(&entry.cmd.reply);
                    collect_referenced_models(&ts, available_imports, imported);
                }
                for field in &entry.cmd.fields {
                    let ts = field_ts_type(field);
                    collect_referenced_models(&ts, available_imports, imported);
                }
            }
        }
        for name in &self.event_enum_names {
            if let Some(&n) = available_imports.get(*name) {
                imported.insert(n);
            }
        }
    }
}

pub(super) fn discover_ws_surface<'a>(
    catalog: &'a ContractCatalog,
    existing_names: &BTreeSet<&'a str>,
) -> Result<WsSurface<'a>, Error> {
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

    let mut command_enum_names: Vec<String> = Vec::new();
    let mut commands: Vec<WsCommandEntry> = Vec::new();
    for m in &cmd_models {
        command_enum_names.push(m.name.clone());
        let tag = m.tag.as_deref().unwrap_or("command").to_string();
        for cmd in &m.commands {
            commands.push(WsCommandEntry {
                cmd: cmd.clone(),
                tag: tag.clone(),
                content: m.content.clone(),
                untagged: m.untagged,
            });
        }
    }
    if let Some(ref synth) = synthetic_cmd_model {
        command_enum_names.push(synth.name.clone());
        let tag = synth.tag.as_deref().unwrap_or("command").to_string();
        for cmd in &synth.commands {
            commands.push(WsCommandEntry {
                cmd: cmd.clone(),
                tag: tag.clone(),
                content: synth.content.clone(),
                untagged: synth.untagged,
            });
        }
    }

    let event_name_set: BTreeSet<&str> = catalog.events.iter().map(String::as_str).collect();
    let (event_enum_names, has_uncovered_events) = if event_name_set.is_empty() {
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
            let mut field_referenced: BTreeSet<&str> = BTreeSet::new();
            for m in &catalog.models {
                for f in &m.fields {
                    let ts = field_ts_type(f);
                    collect_referenced_models(&ts, existing_names, &mut field_referenced);
                }
                for v in &m.variants {
                    for f in &v.fields {
                        let ts = field_ts_type(f);
                        collect_referenced_models(&ts, existing_names, &mut field_referenced);
                    }
                }
                for c in &m.commands {
                    let reply_ts = rust_type_to_ts(&c.reply);
                    collect_referenced_models(&reply_ts, existing_names, &mut field_referenced);
                    for f in &c.fields {
                        let ts = field_ts_type(f);
                        collect_referenced_models(&ts, existing_names, &mut field_referenced);
                    }
                }
            }
            for op in &catalog.operations {
                let resp_ts = rust_type_to_ts(&op.response);
                collect_referenced_models(&resp_ts, existing_names, &mut field_referenced);
                for opt_ty in [&op.body, &op.path_params, &op.query, &op.headers]
                    .into_iter()
                    .flatten()
                {
                    let ts = rust_type_to_ts(opt_ty);
                    collect_referenced_models(&ts, existing_names, &mut field_referenced);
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

    Ok(WsSurface {
        synthetic_cmd_model,
        command_enum_names,
        event_enum_names,
        has_events: !catalog.events.is_empty(),
        has_uncovered_events,
        commands,
    })
}

pub(super) fn resolve_ws_method_names(cmds: &[WsCommandEntry]) -> Result<Vec<String>, Error> {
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
                format!(
                    "command `{}` collides with another WebSocket client method `{resolved}`",
                    entry.cmd.name
                ),
            ));
        }
        final_names.push(resolved);
    }
    Ok(final_names)
}

pub(super) fn render_ws_client_section(
    out: &mut String,
    surface: &WsSurface<'_>,
    ws_method_names: &[String],
    model_map: &BTreeMap<&str, &ModelSchema>,
    model_overrides: &BTreeMap<String, String>,
) {
    let event_ts = if !surface.event_enum_names.is_empty() {
        if surface.has_uncovered_events {
            format!("{} | unknown", surface.event_enum_names.join(" | "))
        } else {
            surface.event_enum_names.join(" | ")
        }
    } else if surface.has_events {
        "unknown".to_string()
    } else {
        "never".to_string()
    };

    if surface.commands.is_empty() {
        writeln!(
            out,
            "export type ContractWsClient<_SendOptions extends PactumWsSendOptions = PactumWsSendOptions> = PactumWsBaseClient<{event_ts}>;\n"
        )
        .expect("write events-only ContractWsClient");
        writeln!(
            out,
            "export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(\n  options: PactumWsClientOptions<SendOptions>,\n): ContractWsClient<SendOptions> {{\n  return createWsEventSession<{event_ts}, SendOptions>(options);\n}}"
        )
        .expect("write events-only createWsClient");
        return;
    }

    let cmd_union_ts = if surface.command_enum_names.is_empty() {
        "never".to_string()
    } else {
        surface.command_enum_names.join(" | ")
    };

    let mut replies: Vec<String> = Vec::new();
    for entry in &surface.commands {
        let r = if entry.cmd.reply.trim() == "()" {
            "void".to_string()
        } else {
            rust_type_to_ts(&entry.cmd.reply)
        };
        if !replies.contains(&r) {
            replies.push(r);
        }
    }
    let reply_union_ts = replies.join(" | ");

    writeln!(
        out,
        "export type ContractWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions> = PactumWsBaseClient<{event_ts}> & {{"
    )
    .expect("write ContractWsClient start");
    writeln!(
        out,
        "  /** Send a raw typed command envelope and await its correlated reply. */\n  send(command: {cmd_union_ts}, init?: SendOptions): Promise<{reply_union_ts}>;"
    )
    .expect("write ws send sig");

    for (entry, method_name) in surface.commands.iter().zip(ws_method_names.iter()) {
        let method_key = format_ts_key(method_name);
        let reply_ts = if entry.cmd.reply.trim() == "()" {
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

    out.push_str("const __PACTUM_WS_COMMANDS = {\n");
    for (entry, method_name) in surface.commands.iter().zip(ws_method_names.iter()) {
        let method_key = format_ts_obj_key(method_name);
        let wire_lit = json_literal(&entry.cmd.name);
        let has_input = !entry.cmd.fields.is_empty();
        let expects_reply = entry.cmd.reply.trim() != "()";
        let mut fields = vec![format!("wire: {wire_lit}")];
        if entry.untagged {
            fields.push("untagged: true".to_string());
        } else {
            fields.push(format!("tag: {}", json_literal(&entry.tag)));
            if let Some(ref content_key) = entry.content {
                fields.push(format!("content: {}", json_literal(content_key)));
            }
        }
        fields.push(format!("hasInput: {has_input}"));
        fields.push(format!("expectsReply: {expects_reply}"));
        writeln!(out, "  {method_key}: {{ {} }},", fields.join(", "))
            .expect("write ws cmd spec");
    }
    out.push_str("} as const;\n\n");

    writeln!(
        out,
        "export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(\n  options: PactumWsClientOptions<SendOptions>,\n): ContractWsClient<SendOptions> {{\n  return bindWsClient<{event_ts}, SendOptions, ContractWsClient<SendOptions>>(options, __PACTUM_WS_COMMANDS);\n}}"
    )
    .expect("write createWsClient");
}
