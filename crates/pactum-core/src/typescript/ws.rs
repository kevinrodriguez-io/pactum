use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use pactum_annotations::{CommandSpec, ModelKind, ModelSchema};

use crate::catalog::ContractCatalog;
use crate::error::Error;

use super::push_template;
use super::types::{
    collect_referenced_models, field_ts_type, fields_all_optional, format_ts_key, json_literal,
    render_inline_object_type, rust_type_to_ts, to_lower_camel_case, write_jsdoc,
};

const WS_RUNTIME_TS: &str = include_str!("templates/ws_runtime.ts");
const WS_SESSION_TS: &str = include_str!("templates/ws_session.ts");
const WS_EVENT_SESSION_TS: &str = include_str!("templates/ws_event_session.ts");

pub(super) const RESERVED_WS_CLIENT_EXPORTS: &[&str] = &[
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
            // Avoid falsely pulling in domain field enums whose variants happen to be a subset
            // of `catalog.events` when other non-field event enums already cover the same events.
            let mut field_referenced: BTreeSet<&str> = BTreeSet::new();
            for m in &catalog.models {
                if m.kind == ModelKind::Struct {
                    for f in &m.fields {
                        let ts = field_ts_type(f);
                        collect_referenced_models(&ts, existing_names, &mut field_referenced);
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
    push_template(out, WS_RUNTIME_TS);

    let has_commands = !surface.commands.is_empty();
    if has_commands {
        push_template(out, WS_SESSION_TS);
    } else {
        push_template(out, WS_EVENT_SESSION_TS);
    }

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

    let cmd_union_ts = if surface.command_enum_names.is_empty() {
        "never".to_string()
    } else {
        surface.command_enum_names.join(" | ")
    };

    let reply_union_ts = if surface.commands.is_empty() {
        "never".to_string()
    } else {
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
    out.push_str(
        r#"  /** Subscribe to uncorrelated server errors (`PactumWsError`) or transport errors. Returns an unsubscribe function. */
  onError(listener: (error: unknown) => void): () => void;
  /** Subscribe to transport close notifications. Returns an unsubscribe function. */
  onClose(listener: (reason?: unknown) => void): () => void;
  /** Close the underlying transport and reject any pending commands. */
  close(code?: number, reason?: string): void | Promise<void>;
"#,
    );

    for (entry, method_name) in surface.commands.iter().zip(ws_method_names.iter()) {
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

    out.push_str(
        r#"export function createWsClient(
  options: PactumWebSocketOptions & {
    defaultTimeoutMs?: number | undefined;
    makeId?: (() => string) | undefined;
  },
): ContractWsClient<PactumWsSendOptions>;
export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(
  options: {
    transport: PactumWsTransport<SendOptions>;
    defaultTimeoutMs?: number | undefined;
    makeId?: (() => string) | undefined;
  },
): ContractWsClient<SendOptions>;
export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(
  options: PactumWsClientOptions<SendOptions>,
): ContractWsClient<SendOptions>;
export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>(
  options: PactumWsClientOptions<SendOptions>,
): ContractWsClient<SendOptions> {
"#,
    );

    if !has_commands {
        writeln!(
            out,
            "  return __pactumCreateWsEventSession<{event_ts}, SendOptions>(options);\n}}"
        )
        .expect("write events-only ws client");
        return;
    }

    writeln!(
        out,
        "  const {{ base, sendEnvelope }} = __pactumCreateWsSession<{event_ts}, SendOptions>(options);\n  return {{\n    ...base,"
    )
    .expect("write ws session binding");
    writeln!(
        out,
        "    async send(command: {cmd_union_ts}, init?: SendOptions): Promise<{reply_union_ts}> {{\n      return (await sendEnvelope(command, init)) as {reply_union_ts};\n    }},"
    )
    .expect("write ws send impl");

    for (entry, method_name) in surface.commands.iter().zip(ws_method_names.iter()) {
        let method_key = format_ts_key(method_name);
        let is_unit_reply = entry.cmd.reply.trim() == "()";
        let reply_ts = if is_unit_reply {
            "void".to_string()
        } else {
            rust_type_to_ts(&entry.cmd.reply)
        };
        let tag_key = format_ts_key(&entry.tag);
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
            } else if let Some(ref content_key) = entry.content {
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
