"use client";

import React, { useState } from "react";
import Link from "next/link";
import { AnimatePresence, motion } from "motion/react";
import { SITE_VERSION } from "@/lib/site";
import { trackEvent } from "@/lib/analytics";
import { ArrowRightIcon, TerminalIcon } from "@/components/icons";
import { CopyButton } from "@/components/copy-button";

const INSTALL_MODES = [
  {
    id: "cli",
    label: "CLI",
    command: "cargo install cargo-pactum",
    note: "Installs cargo pactum and pactum (pair with boltffi_cli 0.33.2 for polyglot bindgen)",
  },
  {
    id: "skill",
    label: "Agent Skill",
    command: "npx skills add kevinrodriguez-io/pactum",
    note: "Claude Code, Cursor, Codex, Antigravity, Gemini CLI (offline: cargo pactum skill)",
  },
  {
    id: "ts",
    label: "TS Client",
    command: "npm install pactum-client",
    note: "Zero-dependency typed HTTP and WebSocket runtime for generated clients",
  },
] as const;

type PhaseId = "normalize" | "validate" | "wire";

const PHASES: {
  id: PhaseId;
  step: string;
  label: string;
  highlightLines: number[];
  artifactTitle: string;
  artifactBody: string;
  statusTag: string;
}[] = [
  {
    id: "normalize",
    step: "01",
    label: "Normalize",
    highlightLines: [3, 8, 9, 10, 11],
    artifactTitle: "Canonical wire struct before checks run",
    statusTag: "Normalize",
    artifactBody: `{
  "hostHandle": "alice_dev",
  "reachAt": "alice@example.com",
  "startAtMs": 1765000000000,
  "endAtMs": 1765003600000
}`,
  },
  {
    id: "validate",
    step: "02",
    label: "Validate",
    highlightLines: [4, 5, 6, 8, 10],
    artifactTitle: "Structured FieldIssue using camelCase wire keys",
    statusTag: "422 Invalid",
    artifactBody: `{
  "code": "INVALID",
  "issues": [{
    "field": "endAtMs",
    "code": "INVALID_WINDOW",
    "reason": "end time must be after start time"
  }]
}`,
  },
  {
    id: "wire",
    step: "03",
    label: "Wire + Schemas",
    highlightLines: [1, 14, 17, 18, 19, 20, 21, 22],
    artifactTitle: "Typed Endpoint, MsgPack/JSON codecs & OpenAPI 3.1",
    statusTag: "9 Targets",
    artifactBody: `Endpoint::CreateBooking -> POST /api/bookings = 201
Codecs                  -> Format::Binary | Format::Json
Exports                 -> IDL · JSON Schema · OpenAPI 3.1 · TS · Agent Tools`,
  },
];

const HERO_CONTRACT_LINES = [
  `#[export]`,
  `#[derive(Serialize, Deserialize, Model)]`,
  `#[serde(rename_all = "camelCase")]`,
  `#[constraint(self.end_at_ms > self.start_at_ms,`,
  `    code = "INVALID_WINDOW", field = "endAtMs",`,
  `    reason = "end time must be after start time")]`,
  `pub struct CreateBookingBody {`,
  `    #[check(rule = handle)] // norm(trim, lowercase)`,
  `    pub host_handle: String,`,
  `    #[norm(trim)] #[check(any(email, phone))]`,
  `    pub reach_at: String,`,
  `    pub start_at_ms: i64, pub end_at_ms: i64,`,
  `}`,
  `#[export]`,
  `#[derive(Serialize, Deserialize, Model)]`,
  `#[serde(rename_all = "camelCase")]`,
  `pub struct BookingView { pub id: i64, pub host_handle: String }`,
  `contract! {`,
  `    operations: [`,
  `        create_booking(CreateBookingBody) -> BookingView @ POST "/api/bookings" = 201,`,
  `    ],`,
  `}`,
];

export function HeroSection() {
  const [installId, setInstallId] = useState<(typeof INSTALL_MODES)[number]["id"]>("cli");
  const [phaseId, setPhaseId] = useState<PhaseId>("normalize");

  const activeInstall =
    INSTALL_MODES.find((m) => m.id === installId) ?? INSTALL_MODES[0];
  const activePhase = PHASES.find((p) => p.id === phaseId) ?? PHASES[0];

  return (
    <section className="border-b border-[var(--border)] bg-[var(--ground)]">
      <div className="mx-auto max-w-[1280px] px-4 pt-12 pb-16 sm:px-6 lg:pt-20 lg:pb-24">
        <div className="grid grid-cols-1 items-start gap-10 lg:grid-cols-12 lg:gap-8 xl:gap-10">
          {/* Left column: Asymmetric editorial lead */}
          <div className="min-w-0 lg:col-span-5">
            <div className="mb-6 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[12px] text-[var(--muted)] [font-variant-numeric:tabular-nums]">
              <span className="inline-flex items-center gap-1.5 text-[var(--ink)]">
                <span className="h-1.5 w-1.5 rounded-full bg-[var(--accent)]" />
                v{SITE_VERSION}
              </span>
              <span aria-hidden="true">·</span>
              <span>Rust 1.90+</span>
              <span aria-hidden="true">·</span>
              <span>Zero IO</span>
              <span aria-hidden="true">·</span>
              <span>Apache-2.0</span>
            </div>

            <h1 className="text-[2.2rem] leading-[1.06] font-semibold tracking-[-0.04em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.75rem] xl:text-[3.1rem]">
              Write contracts and domain logic once. Ship them to nine runtimes.
            </h1>

            <p className="mt-5 max-w-[46ch] text-[15.5px] leading-[1.65] text-[var(--ink-secondary)] [text-wrap:pretty] sm:text-[16px]">
              Define wire models, normalization pipelines, validation rules, typed
              routes, and pure business logic in a zero-IO Rust crate. Compile
              identical codecs, schemas, and behavior via BoltFFI for Rust,
              TypeScript, Browser &amp; Node.js WASM, Swift, Kotlin, Java,
              Python, and C#.
            </p>

            <div className="mt-8 flex flex-wrap items-center gap-3">
              <Link
                href="/docs/getting-started"
                onClick={() =>
                  trackEvent("navigation_clicked", {
                    source: "hero_cta",
                    label: "Read the Docs",
                    destination: "/docs/getting-started",
                  })
                }
                className="tactile inline-flex h-11 items-center gap-2 rounded-[10px] bg-[var(--ink)] px-5 text-[14px] font-medium text-[var(--ground)] hover:opacity-90"
              >
                <span>Read the Docs</span>
                <ArrowRightIcon size={15} />
              </Link>
              <Link
                href="/docs/for-agents"
                onClick={() =>
                  trackEvent("navigation_clicked", {
                    source: "hero_cta",
                    label: "Docs for Agents",
                    destination: "/docs/for-agents",
                  })
                }
                className="tactile inline-flex h-11 items-center gap-2 rounded-[10px] bg-[var(--surface)] px-4 text-[14px] font-medium text-[var(--ink)] shadow-[var(--shadow-card)] hover:bg-[var(--well)]"
              >
                <TerminalIcon size={15} className="text-[var(--accent)]" />
                <span>Docs for Agents</span>
              </Link>
              <a
                href="/llms.txt"
                onClick={() =>
                  trackEvent("external_link_clicked", {
                    source: "hero_cta",
                    label: "/llms.txt",
                    destination: "/llms.txt",
                    category: "agent_endpoint",
                  })
                }
                className="tactile inline-flex h-11 items-center rounded-[10px] px-3 font-mono text-[12.5px] text-[var(--muted)] hover:text-[var(--ink)]"
              >
                /llms.txt
              </a>
            </div>

            {/* Tactile 3-mode install bar with concentric geometry */}
            <div className="mt-8 w-full max-w-[520px] rounded-[14px] bg-[var(--surface)] p-1.5 shadow-[var(--shadow-card)]">
              <div className="flex items-center justify-between gap-2 px-1 pt-0.5 pb-1.5">
                <div
                  role="tablist"
                  aria-label="Install method"
                  className="inline-flex items-center gap-0.5 rounded-[8px] bg-[var(--well)] p-0.5"
                >
                  {INSTALL_MODES.map((mode) => {
                    const active = mode.id === installId;
                    return (
                      <button
                        key={mode.id}
                        role="tab"
                        type="button"
                        aria-selected={active}
                        onClick={() => {
                          if (mode.id !== installId) {
                            trackEvent("inspector_tab_viewed", {
                              component: "hero_install",
                              tab_id: mode.id,
                              tab_label: mode.label,
                            });
                          }
                          setInstallId(mode.id);
                        }}
                        className={`tactile relative rounded-[6px] px-2.5 py-1 text-[12px] font-medium transition-colors ${
                          active
                            ? "text-[var(--ink)]"
                            : "text-[var(--muted)] hover:text-[var(--ink-secondary)]"
                        }`}
                      >
                        {active && (
                          <motion.span
                            layoutId="hero-install-tab"
                            transition={{
                              type: "spring",
                              stiffness: 500,
                              damping: 38,
                              mass: 0.8,
                            }}
                            className="absolute inset-0 rounded-[6px] bg-[var(--surface)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                          />
                        )}
                        <span className="relative z-10">{mode.label}</span>
                      </button>
                    );
                  })}
                </div>
                <span className="hidden font-mono text-[11px] text-[var(--muted)] sm:inline">
                  shell
                </span>
              </div>

              <div className="flex items-center justify-between gap-2 rounded-[9px] border border-[var(--border)] bg-[var(--well)] px-3 py-2">
                <div className="flex min-w-0 items-center gap-2 overflow-x-auto font-mono text-[13px] text-[var(--ink)]">
                  <span className="select-none text-[var(--accent)]">$</span>
                  <code className="whitespace-nowrap">{activeInstall.command}</code>
                </div>
                <CopyButton
                  text={activeInstall.command}
                  compact
                  label={`Copy ${activeInstall.label} install command`}
                  analyticsSource="hero_install"
                />
              </div>

              <p className="px-2 pt-1.5 pb-1 text-[12px] text-[var(--muted)]">
                {activeInstall.note}
              </p>
            </div>
          </div>

          {/* Right column: Interactive Contract Phase Inspector */}
          <div className="min-w-0 lg:col-span-7">
            <div className="overflow-hidden rounded-[16px] bg-[var(--surface)] p-1.5 shadow-[var(--shadow-card)]">
              <div className="flex items-center justify-between gap-2 px-2.5 py-2">
                <span className="min-w-0 truncate font-mono text-[12px] font-medium whitespace-nowrap text-[var(--ink-secondary)]">
                  bookings-contract/src/lib.rs
                </span>
                <div
                  role="tablist"
                  aria-label="Contract pipeline phase"
                  className="inline-flex shrink-0 items-center gap-0.5 rounded-[8px] bg-[var(--well)] p-0.5"
                >
                  {PHASES.map((phase) => {
                    const active = phase.id === phaseId;
                    return (
                      <button
                        key={phase.id}
                        role="tab"
                        type="button"
                        aria-selected={active}
                        onClick={() => {
                          if (phase.id !== phaseId) {
                            trackEvent("inspector_tab_viewed", {
                              component: "hero_phase",
                              tab_id: phase.id,
                              tab_label: phase.label,
                            });
                          }
                          setPhaseId(phase.id);
                        }}
                        className={`tactile relative rounded-[6px] px-2 py-1 font-mono text-[11px] font-medium ${
                          active
                            ? "text-[var(--ink)]"
                            : "text-[var(--muted)] hover:text-[var(--ink-secondary)]"
                        }`}
                      >
                        {active && (
                          <motion.span
                            layoutId="hero-phase-pill"
                            transition={{
                              type: "spring",
                              stiffness: 500,
                              damping: 38,
                              mass: 0.8,
                            }}
                            className="absolute inset-0 rounded-[6px] bg-[var(--surface)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                          />
                        )}
                        <span className="relative z-10">{phase.label}</span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="overflow-x-auto rounded-[11px] border border-[var(--border)] bg-[var(--well)] py-3 font-mono text-[12.5px] leading-[1.68] [font-variant-numeric:tabular-nums]">
                {HERO_CONTRACT_LINES.map((line, i) => {
                  const lineNo = i + 1;
                  const highlighted = activePhase.highlightLines.includes(lineNo);
                  return (
                    <div
                      key={lineNo}
                      className={`flex gap-3 px-3 transition-colors duration-150 ${
                        highlighted
                          ? "bg-[var(--accent-soft)] text-[var(--ink)]"
                          : "text-[var(--ink-secondary)]"
                      }`}
                    >
                      <span
                        className={`w-4 shrink-0 select-none text-right ${
                          highlighted ? "text-[var(--accent)]" : "text-[var(--muted)]/70"
                        }`}
                      >
                        {lineNo}
                      </span>
                      <span className="whitespace-pre">{line}</span>
                    </div>
                  );
                })}
              </div>

              <div className="mt-1.5 rounded-[11px] border border-[var(--border)] bg-[var(--ground)] p-3">
                <div className="mb-2 flex items-center justify-between gap-2">
                  <span className="text-[12px] font-medium text-[var(--ink)]">
                    {activePhase.artifactTitle}
                  </span>
                  <span className="rounded-[5px] border border-[var(--border)] bg-[var(--surface)] px-1.5 py-0.5 font-mono text-[10.5px] font-medium text-[var(--accent)] [font-variant-numeric:tabular-nums]">
                    {activePhase.statusTag}
                  </span>
                </div>
                <AnimatePresence mode="wait" initial={false}>
                  <motion.pre
                    key={activePhase.id}
                    initial={{ opacity: 0, y: 4 }}
                    animate={{ opacity: 1, y: 0 }}
                    exit={{ opacity: 0, y: -4 }}
                    transition={{ duration: 0.16, ease: [0.23, 1, 0.32, 1] }}
                    className="overflow-x-auto font-mono text-[12px] leading-[1.65] whitespace-pre-wrap break-words text-[var(--ink-secondary)] sm:whitespace-pre"
                  >
                    <code>{activePhase.artifactBody}</code>
                  </motion.pre>
                </AnimatePresence>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
