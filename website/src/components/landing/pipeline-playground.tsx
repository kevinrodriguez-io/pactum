"use client";

import React, { useEffect, useMemo, useRef, useState } from "react";
import { motion } from "motion/react";
import { trackEvent } from "@/lib/analytics";
import { CopyButton } from "@/components/copy-button";
import {
  loadPlaygroundWasm,
  type ContractArtifacts,
  type PipelineEvalResult,
  type PlaygroundWasmEngine,
  type ScopeMode,
} from "@/lib/playground-wasm";

interface DraftInput {
  hostHandle: string;
  reachAt: string;
  tagsRaw: string;
  startAtMs: string;
  endAtMs: string;
}

type ArtifactTabId = "openapi" | "typescriptClient" | "jsonSchema" | "agentTools";

const ARTIFACT_TABS: { id: ArtifactTabId; label: string; filename: string }[] = [
  { id: "openapi", label: "OpenAPI 3.1", filename: "openapi.json" },
  { id: "typescriptClient", label: "TypeScript Client", filename: "client.generated.ts" },
  { id: "jsonSchema", label: "JSON Schema", filename: "schema.json" },
  { id: "agentTools", label: "Agent Tools", filename: "agent-tools.json" },
];

const PRESETS: { id: string; label: string; scope: ScopeMode; input: DraftInput }[] = [
  {
    id: "valid",
    label: "Valid draft",
    scope: "client",
    input: {
      hostHandle: "alice_dev",
      reachAt: "alice@example.com",
      tagsRaw: "rust, wasm, api",
      startAtMs: "1765000000000",
      endAtMs: "1765003600000",
    },
  },
  {
    id: "norm",
    label: "Needs normalization",
    scope: "client",
    input: {
      hostHandle: "  Alice_Dev  ",
      reachAt: "  alice@example.com ",
      tagsRaw: " Rust , Web-API , rust ",
      startAtMs: "1765000000000",
      endAtMs: "1765003600000",
    },
  },
  {
    id: "constraint",
    label: "Constraint failure",
    scope: "client",
    input: {
      hostHandle: "a",
      reachAt: "not-an-email",
      tagsRaw: "valid-tag, Bad Tag!",
      startAtMs: "1765003600000",
      endAtMs: "1765000000000",
    },
  },
  {
    id: "server-async",
    label: "Server async check",
    scope: "server",
    input: {
      hostHandle: "alice_dev",
      reachAt: "taken@acme.dev",
      tagsRaw: "rust, server",
      startAtMs: "1765000000000",
      endAtMs: "1765003600000",
    },
  },
];

function parseSafeInt(raw: string): number {
  const n = Number(raw);
  return Number.isFinite(n) ? Math.trunc(n) : 0;
}

function parseTags(raw: string): string[] {
  return raw
    .split(",")
    .map((t) => t.trim())
    .filter((t) => t.length > 0);
}

export function PipelinePlayground() {
  const [scope, setScope] = useState<ScopeMode>("client");
  const [input, setInput] = useState<DraftInput>(PRESETS[1].input);
  const [engine, setEngine] = useState<PlaygroundWasmEngine | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [artifacts, setArtifacts] = useState<ContractArtifacts | null>(null);
  const [artifactTab, setArtifactTab] = useState<ArtifactTabId>("openapi");
  const [showHex, setShowHex] = useState(false);
  const focusValueRef = useRef<string>("");

  function handleFieldFocus(value: string) {
    focusValueRef.current = value;
  }

  function handleFieldBlur(fieldName: string, value: string) {
    if (value !== focusValueRef.current) {
      trackEvent("playground_interacted", {
        action: "edit_field",
        target: fieldName,
      });
    }
  }

  useEffect(() => {
    let active = true;
    loadPlaygroundWasm()
      .then((loaded) => {
        if (!active) return;
        setEngine(loaded);
        setArtifacts(loaded.renderArtifacts());
      })
      .catch((err: unknown) => {
        if (!active) return;
        setLoadError(err instanceof Error ? err.message : "Failed to load Rust WASM");
      });
    return () => {
      active = false;
    };
  }, []);

  const evaluated = useMemo<{
    result: PipelineEvalResult | null;
    elapsedMs: number | null;
  }>(() => {
    if (!engine) {
      return { result: null, elapsedMs: null };
    }
    const start = performance.now();
    const result = engine.evalPipeline({
      scope,
      hostHandle: input.hostHandle,
      reachAt: input.reachAt,
      tags: parseTags(input.tagsRaw),
      startAtMs: parseSafeInt(input.startAtMs),
      endAtMs: parseSafeInt(input.endAtMs),
    });
    const elapsedMs = performance.now() - start;
    return { result, elapsedMs };
  }, [engine, input, scope]);

  const result = evaluated.result;
  const isOk = result?.ok ?? false;
  const gzipKb = engine ? (engine.meta.gzipBytes / 1024).toFixed(1) : null;
  const savingsPct =
    result?.jsonBytes && result?.msgpackBytes
      ? Math.max(0, Math.round(((result.jsonBytes - result.msgpackBytes) / result.jsonBytes) * 100))
      : null;

  const activeArtifactContent = artifacts ? artifacts[artifactTab] : "";
  const activeArtifactMeta =
    ARTIFACT_TABS.find((t) => t.id === artifactTab) ?? ARTIFACT_TABS[0];

  return (
    <section className="border-b border-[var(--border)] bg-[var(--well)]/45">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="mb-8 flex flex-col justify-between gap-4 lg:flex-row lg:items-end">
          <div className="max-w-2xl">
            <div className="mb-3 inline-flex items-center gap-2 rounded-full border border-[var(--border)] bg-[var(--surface)] px-3 py-1 font-mono text-[11px] text-[var(--ink-secondary)]">
              <span
                className={`h-2 w-2 rounded-full ${
                  engine
                    ? "bg-[var(--success)]"
                    : loadError
                      ? "bg-[var(--danger)]"
                      : "bg-[var(--accent)]"
                }`}
              />
              {engine ? (
                <span className="[font-variant-numeric:tabular-nums]">
                  Real Rust WASM · {gzipKb} KiB gz
                  {evaluated.elapsedMs !== null
                    ? ` · ${evaluated.elapsedMs.toFixed(2)} ms`
                    : ""}
                </span>
              ) : loadError ? (
                <span>WASM load error</span>
              ) : (
                <span>Loading Rust WASM…</span>
              )}
            </div>

            <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.1rem]">
              Two-phase Normalize → Validate, live in Rust WASM.
            </h2>
            <p className="mt-2.5 text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
              Every <code className="font-mono text-[13.5px]">encode_*</code> and{" "}
              <code className="font-mono text-[13.5px]">decode_*</code> runs
              compiled Rust normalization first, then field rules, collection
              checks, cross-field constraints, and host-resolved async callbacks.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            {PRESETS.map((preset) => (
              <button
                key={preset.id}
                type="button"
                onClick={() => {
                  setScope(preset.scope);
                  setInput(preset.input);
                  trackEvent("playground_interacted", {
                    action: "preset",
                    target: preset.id,
                    value: preset.label,
                  });
                }}
                className="tactile rounded-[8px] border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1.5 text-[12px] font-medium text-[var(--ink-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
              >
                {preset.label}
              </button>
            ))}
          </div>
        </div>

        <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
          {/* Input form */}
          <div className="rounded-[14px] bg-[var(--surface)] p-5 shadow-[var(--shadow-card)] lg:col-span-5">
            <div className="mb-4 flex items-center justify-between gap-2">
              <span className="font-mono text-[12px] font-medium text-[var(--ink)]">
                Draft CreateBookingBody
              </span>

              <div
                role="tablist"
                aria-label="Validation scope"
                className="inline-flex items-center gap-0.5 rounded-[8px] bg-[var(--well)] p-0.5"
              >
                {(["client", "server"] as const).map((mode) => {
                  const active = scope === mode;
                  return (
                    <button
                      key={mode}
                      role="tab"
                      type="button"
                      aria-selected={active}
                      onClick={() => {
                        if (mode !== scope) {
                          trackEvent("playground_interacted", {
                            action: "scope",
                            target: "validation_scope",
                            value: mode,
                          });
                        }
                        setScope(mode);
                      }}
                      className={`tactile relative rounded-[6px] px-2.5 py-1 font-mono text-[11px] font-medium ${
                        active ? "text-[var(--ink)]" : "text-[var(--muted)]"
                      }`}
                    >
                      {active && (
                        <motion.span
                          layoutId="playground-scope-pill"
                          transition={{
                            type: "spring",
                            stiffness: 500,
                            damping: 38,
                            mass: 0.8,
                          }}
                          className="absolute inset-0 rounded-[6px] bg-[var(--surface)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                        />
                      )}
                      <span className="relative z-10">
                        {mode === "client" ? "Client scope" : "Server async"}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="space-y-3.5">
              <div>
                <label
                  htmlFor="pg-handle"
                  className="mb-1 flex items-center justify-between text-[12px] font-medium text-[var(--ink-secondary)]"
                >
                  <span className="font-mono">hostHandle</span>
                  <span className="font-mono text-[11px] text-[var(--muted)]">
                    rule = handle
                  </span>
                </label>
                <input
                  id="pg-handle"
                  value={input.hostHandle}
                  onFocus={(e) => handleFieldFocus(e.target.value)}
                  onBlur={(e) => handleFieldBlur("hostHandle", e.target.value)}
                  onChange={(e) =>
                    setInput((p) => ({ ...p, hostHandle: e.target.value }))
                  }
                  className="w-full rounded-[8px] border border-[var(--border)] bg-[var(--well)] px-3 py-2 font-mono text-[13px] text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
              </div>

              <div>
                <label
                  htmlFor="pg-reach"
                  className="mb-1 flex items-center justify-between text-[12px] font-medium text-[var(--ink-secondary)]"
                >
                  <span className="font-mono">reachAt</span>
                  <span className="font-mono text-[11px] text-[var(--muted)]">
                    any(email, phone){scope === "server" ? " + resolve" : ""}
                  </span>
                </label>
                <input
                  id="pg-reach"
                  value={input.reachAt}
                  onFocus={(e) => handleFieldFocus(e.target.value)}
                  onBlur={(e) => handleFieldBlur("reachAt", e.target.value)}
                  onChange={(e) =>
                    setInput((p) => ({ ...p, reachAt: e.target.value }))
                  }
                  className="w-full rounded-[8px] border border-[var(--border)] bg-[var(--well)] px-3 py-2 font-mono text-[13px] text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
              </div>

              <div>
                <label
                  htmlFor="pg-tags"
                  className="mb-1 flex items-center justify-between text-[12px] font-medium text-[var(--ink-secondary)]"
                >
                  <span className="font-mono">tags</span>
                  <span className="font-mono text-[11px] text-[var(--muted)]">
                    list(max=5, unique), each(rule=tag)
                  </span>
                </label>
                <input
                  id="pg-tags"
                  value={input.tagsRaw}
                  onFocus={(e) => handleFieldFocus(e.target.value)}
                  onBlur={(e) => handleFieldBlur("tags", e.target.value)}
                  onChange={(e) =>
                    setInput((p) => ({ ...p, tagsRaw: e.target.value }))
                  }
                  className="w-full rounded-[8px] border border-[var(--border)] bg-[var(--well)] px-3 py-2 font-mono text-[13px] text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label
                    htmlFor="pg-start"
                    className="mb-1 block font-mono text-[12px] font-medium text-[var(--ink-secondary)]"
                  >
                    startAtMs
                  </label>
                  <input
                    id="pg-start"
                    value={input.startAtMs}
                    onFocus={(e) => handleFieldFocus(e.target.value)}
                    onBlur={(e) => handleFieldBlur("startAtMs", e.target.value)}
                    onChange={(e) =>
                      setInput((p) => ({ ...p, startAtMs: e.target.value }))
                    }
                    className="w-full rounded-[8px] border border-[var(--border)] bg-[var(--well)] px-3 py-2 font-mono text-[12.5px] text-[var(--ink)] [font-variant-numeric:tabular-nums] focus:border-[var(--accent)] focus:outline-none"
                  />
                </div>
                <div>
                  <label
                    htmlFor="pg-end"
                    className="mb-1 block font-mono text-[12px] font-medium text-[var(--ink-secondary)]"
                  >
                    endAtMs
                  </label>
                  <input
                    id="pg-end"
                    value={input.endAtMs}
                    onFocus={(e) => handleFieldFocus(e.target.value)}
                    onBlur={(e) => handleFieldBlur("endAtMs", e.target.value)}
                    onChange={(e) =>
                      setInput((p) => ({ ...p, endAtMs: e.target.value }))
                    }
                    className="w-full rounded-[8px] border border-[var(--border)] bg-[var(--well)] px-3 py-2 font-mono text-[12.5px] text-[var(--ink)] [font-variant-numeric:tabular-nums] focus:border-[var(--accent)] focus:outline-none"
                  />
                </div>
              </div>
            </div>
          </div>

          {/* Live pipeline output */}
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:col-span-7">
            <div className="flex flex-col overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
              <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--well)] px-4 py-2.5">
                <span className="font-mono text-[12px] font-medium text-[var(--ink)]">
                  1. Normalized Value
                </span>
                <span className="font-mono text-[11px] text-[var(--muted)]">
                  Normalize::normalize()
                </span>
              </div>
              <pre className="flex-1 overflow-x-auto p-4 font-mono text-[12px] leading-[1.65] text-[var(--ink-secondary)] [font-variant-numeric:tabular-nums]">
                <code>
                  {result?.normalized
                    ? JSON.stringify(result.normalized, null, 2)
                    : loadError
                      ? `// ${loadError}`
                      : "// Initializing pactum WASM module…"}
                </code>
              </pre>
            </div>

            <div className="flex flex-col overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
              <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--well)] px-4 py-2.5">
                <span className="font-mono text-[12px] font-medium text-[var(--ink)]">
                  2. Wire Result
                </span>
                {result ? (
                  <span
                    className={`rounded-[5px] px-2 py-0.5 font-mono text-[11px] font-medium [font-variant-numeric:tabular-nums] ${
                      isOk
                        ? "bg-[var(--success-soft)] text-[var(--success)]"
                        : "bg-[var(--danger-soft)] text-[var(--danger)]"
                    }`}
                  >
                    {isOk
                      ? "201 OK · Valid"
                      : `422 Invalid · ${result.issues.length} ${
                          result.issues.length === 1 ? "issue" : "issues"
                        }`}
                  </span>
                ) : (
                  <span className="rounded-[5px] bg-[var(--well)] px-2 py-0.5 font-mono text-[11px] text-[var(--muted)]">
                    WASM
                  </span>
                )}
              </div>

              <div className="flex-1 overflow-x-auto p-4 font-mono text-[12px] leading-[1.65] [font-variant-numeric:tabular-nums]">
                {!result ? (
                  <p className="font-sans text-[12.5px] text-[var(--muted)]">
                    {loadError ?? "Loading compiled Rust contract…"}
                  </p>
                ) : isOk ? (
                  <div className="space-y-3">
                    <div className="rounded-[9px] border border-[var(--border)] bg-[var(--well)] p-3">
                      <div className="text-[11px] text-[var(--muted)]">
                        Encoded live by Rust Format::Json &amp; Format::Binary
                      </div>
                      <div className="mt-2 flex items-center justify-between text-[12.5px] text-[var(--ink)]">
                        <span>JSON payload</span>
                        <span>{result.jsonBytes} B</span>
                      </div>
                      <div className="mt-1 flex items-center justify-between text-[12.5px] text-[var(--ink)]">
                        <span>MessagePack (named)</span>
                        <span className="text-[var(--success)]">
                          {result.msgpackBytes} B
                          {savingsPct !== null ? ` (-${savingsPct}%)` : ""}
                        </span>
                      </div>
                      {result.msgpackHex && (
                        <div className="mt-2.5 border-t border-[var(--border)] pt-2">
                          <button
                            type="button"
                            onClick={() => {
                              const next = !showHex;
                              setShowHex(next);
                              trackEvent("playground_interacted", {
                                action: "toggle_hex",
                                target: "msgpack_hex",
                                value: next ? "open" : "close",
                              });
                            }}
                            className="text-[11px] font-medium text-[var(--accent)] hover:underline"
                          >
                            {showHex ? "Hide" : "Inspect"} MessagePack hex bytes
                          </button>
                          {showHex && (
                            <pre className="mt-1.5 max-h-24 overflow-y-auto whitespace-pre-wrap break-all text-[10.5px] leading-relaxed text-[var(--muted)]">
                              {result.msgpackHex}
                            </pre>
                          )}
                        </div>
                      )}
                    </div>
                    <p className="font-sans text-[12.5px] leading-relaxed text-[var(--muted)]">
                      {scope === "server"
                        ? "Server async resolver passed via JS host callback (reach_available == true). Try typing taken@acme.dev to trigger EMAIL_TAKEN."
                        : "Client scope passed in Rust WASM. Switch to Server async to invoke the host-resolved DB uniqueness callback."}
                    </p>
                  </div>
                ) : (
                  <pre className="whitespace-pre-wrap break-words text-[var(--ink-secondary)]">
                    <code>
                      {JSON.stringify(
                        {
                          code: result.code ?? "INVALID",
                          reason: result.reason ?? "validation failed",
                          issues: result.issues,
                        },
                        null,
                        2,
                      )}
                    </code>
                  </pre>
                )}
              </div>
            </div>
          </div>
        </div>

        {/* Live Contract Artifacts rendered directly by Rust WASM */}
        <div className="mt-6 overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--well)] px-4 py-2.5">
            <div className="flex flex-wrap items-center gap-1.5" role="tablist" aria-label="Generated contract artifacts">
              {ARTIFACT_TABS.map((tab) => {
                const active = artifactTab === tab.id;
                return (
                  <button
                    key={tab.id}
                    role="tab"
                    type="button"
                    aria-selected={active}
                    onClick={() => {
                      if (tab.id !== artifactTab) {
                        trackEvent("inspector_tab_viewed", {
                          component: "playground_artifact",
                          tab_id: tab.id,
                          tab_label: tab.label,
                        });
                      }
                      setArtifactTab(tab.id);
                    }}
                    className={`tactile rounded-[7px] px-2.5 py-1 font-mono text-[11.5px] font-medium transition-colors ${
                      active
                        ? "bg-[var(--surface)] text-[var(--ink)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                        : "text-[var(--muted)] hover:text-[var(--ink-secondary)]"
                    }`}
                  >
                    {tab.label}
                  </button>
                );
              })}
            </div>
            <div className="flex items-center gap-2.5">
              <span className="hidden font-mono text-[11px] text-[var(--muted)] sm:inline">
                {activeArtifactMeta.filename} · rendered live by Rust WASM
              </span>
              {activeArtifactContent && (
                <CopyButton
                  text={activeArtifactContent}
                  compact
                  label={`Copy ${activeArtifactMeta.label}`}
                  analyticsSource="playground_artifact"
                />
              )}
            </div>
          </div>
          <pre className="max-h-72 overflow-auto p-4 font-mono text-[12px] leading-[1.6] text-[var(--ink-secondary)]">
            <code>
              {activeArtifactContent ||
                (loadError
                  ? `// ${loadError}`
                  : "// Waiting for Rust WASM contract_openapi_json() / contract_typescript_client()…")}
            </code>
          </pre>
        </div>
      </div>
    </section>
  );
}
