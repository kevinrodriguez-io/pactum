"use client";

import React, { useMemo, useState } from "react";
import { motion } from "motion/react";

type ScopeMode = "client" | "server";

interface DraftInput {
  hostHandle: string;
  reachAt: string;
  tagsRaw: string;
  startAtMs: string;
  endAtMs: string;
}

interface FieldIssue {
  field: string;
  code: string;
  reason: string;
}

const TAKEN_EMAILS = new Set(["taken@acme.dev", "admin@pactum.dev"]);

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

function isEmail(value: string): boolean {
  return /^[^\s@]+@[^\s@]+\.[^\s@]{2,}$/.test(value);
}

function isPhone(value: string): boolean {
  return /^\+[1-9]\d{6,14}$/.test(value);
}

function runPipeline(input: DraftInput, scope: ScopeMode) {
  // Phase 1: Normalize
  const hostHandle = input.hostHandle.trim().toLowerCase();
  const reachAt = input.reachAt.trim();
  const tags = input.tagsRaw
    .split(",")
    .map((t) => t.trim().toLowerCase())
    .filter((t) => t.length > 0);
  const startAtMs = Number(input.startAtMs);
  const endAtMs = Number(input.endAtMs);

  const normalized = {
    hostHandle,
    reachAt,
    tags,
    startAtMs: Number.isFinite(startAtMs) ? startAtMs : 0,
    endAtMs: Number.isFinite(endAtMs) ? endAtMs : 0,
  };

  // Phase 2: Validate
  const issues: FieldIssue[] = [];

  if (hostHandle.length < 2 || hostHandle.length > 32) {
    issues.push({
      field: "hostHandle",
      code: "STRING_LENGTH",
      reason: "length must be between 2 and 32 characters",
    });
  } else if (!/^[a-z0-9_-]+$/.test(hostHandle)) {
    issues.push({
      field: "hostHandle",
      code: "CHARSET",
      reason: "must contain only characters from a-z0-9_-",
    });
  }

  let reachValid = true;
  if (!isEmail(reachAt) && !isPhone(reachAt)) {
    reachValid = false;
    issues.push({
      field: "reachAt",
      code: "ANY_FAILED",
      reason: "must be a valid email address or E.164 phone number",
    });
  }

  if (tags.length > 5) {
    issues.push({
      field: "tags",
      code: "LIST_MAX",
      reason: "at most 5 tags are allowed",
    });
  }

  const seen = new Set<string>();
  tags.forEach((tag, idx) => {
    if (seen.has(tag)) {
      issues.push({
        field: `tags[${idx}]`,
        code: "LIST_UNIQUE",
        reason: `duplicate tag "${tag}"`,
      });
    }
    seen.add(tag);
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(tag) || tag.length > 24) {
      issues.push({
        field: `tags[${idx}]`,
        code: "SLUG",
        reason: "must be a lowercase slug (1..=24 chars)",
      });
    }
  });

  // Cross-field #[constraint]
  if (!(normalized.endAtMs > normalized.startAtMs)) {
    issues.push({
      field: "endAtMs",
      code: "INVALID_WINDOW",
      reason: "end time must be after start time",
    });
  }

  // Host-resolved async server check (skipped if sync check failed on reachAt)
  if (scope === "server" && reachValid && TAKEN_EMAILS.has(reachAt.toLowerCase())) {
    issues.push({
      field: "reachAt",
      code: "EMAIL_TAKEN",
      reason: "an account with this email already exists",
    });
  }

  const jsonString = JSON.stringify(normalized, null, 2);
  const jsonBytes = new TextEncoder().encode(JSON.stringify(normalized)).length;
  const msgpackApproxBytes = Math.max(24, Math.round(jsonBytes * 0.78));

  return { normalized, issues, jsonString, jsonBytes, msgpackApproxBytes };
}

export function PipelinePlayground() {
  const [scope, setScope] = useState<ScopeMode>("client");
  const [input, setInput] = useState<DraftInput>(PRESETS[1].input);

  const result = useMemo(() => runPipeline(input, scope), [input, scope]);
  const isOk = result.issues.length === 0;

  return (
    <section className="border-b border-[var(--border)] bg-[var(--well)]/45">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="mb-8 flex flex-col justify-between gap-4 lg:flex-row lg:items-end">
          <div className="max-w-2xl">
            <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.1rem]">
              Two-phase Normalize → Validate, live in the browser.
            </h2>
            <p className="mt-2.5 text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
              Every <code className="font-mono text-[13.5px]">encode_*</code> and{" "}
              <code className="font-mono text-[13.5px]">decode_*</code> runs
              normalization first, then field rules, collection checks,
              cross-field constraints, and optional server-scoped async resolvers.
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
                      onClick={() => setScope(mode)}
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
                <code>{result.jsonString}</code>
              </pre>
            </div>

            <div className="flex flex-col overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
              <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--well)] px-4 py-2.5">
                <span className="font-mono text-[12px] font-medium text-[var(--ink)]">
                  2. Wire Result
                </span>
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
              </div>

              <div className="flex-1 overflow-x-auto p-4 font-mono text-[12px] leading-[1.65] [font-variant-numeric:tabular-nums]">
                {isOk ? (
                  <div className="space-y-3">
                    <div className="rounded-[9px] border border-[var(--border)] bg-[var(--well)] p-3">
                      <div className="text-[11px] text-[var(--muted)]">
                        Ready for Format::Json or Format::Binary
                      </div>
                      <div className="mt-2 flex items-center justify-between text-[12.5px] text-[var(--ink)]">
                        <span>JSON payload</span>
                        <span>{result.jsonBytes} B</span>
                      </div>
                      <div className="mt-1 flex items-center justify-between text-[12.5px] text-[var(--ink)]">
                        <span>MessagePack (named)</span>
                        <span className="text-[var(--success)]">
                          ~{result.msgpackApproxBytes} B
                        </span>
                      </div>
                    </div>
                    <p className="font-sans text-[12.5px] leading-relaxed text-[var(--muted)]">
                      {scope === "server"
                        ? "Server async resolver passed (email_available == true). Try typing taken@acme.dev to trigger EMAIL_TAKEN."
                        : "Client scope passed. Switch to Server async to simulate host-resolved DB uniqueness checks."}
                    </p>
                  </div>
                ) : (
                  <pre className="whitespace-pre-wrap break-words text-[var(--ink-secondary)]">
                    <code>
                      {JSON.stringify(
                        {
                          code: "INVALID",
                          reason: "validation failed",
                          issues: result.issues,
                        },
                        null,
                        2
                      )}
                    </code>
                  </pre>
                )}
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
