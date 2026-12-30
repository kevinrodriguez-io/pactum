import React from "react";
import {
  TrackedAnchor,
  TrackedLink,
} from "@/components/analytics/tracked-link";
import { ArrowRightIcon, ArrowUpRightIcon } from "@/components/icons";
import { CopyButton } from "@/components/copy-button";

const AGENT_ENDPOINTS = [
  {
    href: "/llms.txt",
    path: "/llms.txt",
    desc: "Standard llmstxt.org Markdown index of every guide and rule",
  },
  {
    href: "/llms-full.txt",
    path: "/llms-full.txt",
    desc: "Complete single-file Markdown corpus for full-context ingestion",
  },
  {
    href: "/skill.md",
    path: "/skill.md",
    desc: "Canonical Agent Skill mirrored byte-for-byte from `.agents/skills/pactum/`",
  },
  {
    href: "/docs/getting-started.md",
    path: "/docs/<slug>.md",
    desc: "Raw Markdown for any page (or send `Accept: text/markdown` to `/docs/<slug>`)",
  },
  {
    href: "/llms-index.json",
    path: "/llms-index.json",
    desc: "Machine-readable JSON manifest of docs, headings, and skill references",
  },
];

const CLI_STEPS = [
  {
    cmd: "cargo pactum init my-app --with-logic --targets wasm,python",
    note: "Scaffolds workspace, contract crate, pactum.toml, and embedded skill",
  },
  {
    cmd: "cargo pactum add operation create_booking --method POST --path /api/bookings --status 201",
    note: "Adds typed operation metadata and Endpoint variant",
  },
  {
    cmd: "cargo pactum check && cargo pactum diff --against main",
    note: "Verifies zero-IO isolation and blocks breaking wire changes in CI",
  },
  {
    cmd: "cargo pactum bindgen --all && cargo pactum ts --client --out src/api.ts",
    note: "Rebuilds BoltFFI targets (Swift, Kotlin, Java, C#, Python, Browser & Node WASM) and zero-WASM TypeScript client",
  },
];

export function AgentReadySection() {
  return (
    <section className="border-b border-[var(--border)] bg-[var(--well)]/45">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="mb-10 max-w-2xl">
          <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.1rem]">
            Built for human engineers and coding agents alike.
          </h2>
          <p className="mt-2.5 text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
            Humans get a crisp CLI and interactive docs. Coding agents get an
            embedded Agent Skill, raw Markdown endpoints,{" "}
            <code className="font-mono text-[13.5px]">Accept: text/markdown</code>{" "}
            negotiation, and built-in{" "}
            <code className="font-mono text-[13.5px]">
              contract_agent_tools_json()
            </code>{" "}
            rendering.
          </p>
        </div>

        <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
          {/* Left: Human CLI workflow */}
          <div className="flex flex-col justify-between rounded-[14px] bg-[var(--surface)] p-5 shadow-[var(--shadow-card)] lg:col-span-6">
            <div>
              <div className="mb-4 flex items-center justify-between">
                <h3 className="text-[15.5px] font-semibold tracking-[-0.015em] text-[var(--ink)]">
                  Human &amp; CI Workflow
                </h3>
                <TrackedLink
                  href="/docs/cli"
                  analyticsSource="agent_section_cta"
                  analyticsLabel="CLI Reference"
                  className="inline-flex items-center gap-1 font-mono text-[12px] text-[var(--muted)] hover:text-[var(--accent)]"
                >
                  <span>CLI Reference</span>
                  <ArrowRightIcon size={13} />
                </TrackedLink>
              </div>

              <div className="space-y-3">
                {CLI_STEPS.map((step) => (
                  <div
                    key={step.cmd}
                    className="rounded-[10px] border border-[var(--border)] bg-[var(--well)] p-3"
                  >
                    <div className="flex items-start justify-between gap-2">
                      <code className="overflow-x-auto font-mono text-[12px] text-[var(--ink)]">
                        <span className="mr-1.5 select-none text-[var(--accent)]">
                          $
                        </span>
                        {step.cmd}
                      </code>
                      <CopyButton
                        text={step.cmd}
                        compact
                        className="shrink-0"
                        label={`Copy CLI: ${step.cmd.split(" ").slice(0, 3).join(" ")}`}
                        analyticsSource="agent_cli_step"
                      />
                    </div>
                    <p className="mt-1.5 text-[12px] text-[var(--muted)]">
                      {step.note}
                    </p>
                  </div>
                ))}
              </div>
            </div>
          </div>

          {/* Right: Agent-native docs & skill */}
          <div className="flex flex-col justify-between rounded-[14px] bg-[var(--surface)] p-5 shadow-[var(--shadow-card)] lg:col-span-6">
            <div>
              <div className="mb-4 flex items-center justify-between">
                <h3 className="text-[15.5px] font-semibold tracking-[-0.015em] text-[var(--ink)]">
                  Agent-First Endpoints &amp; Skill
                </h3>
                <TrackedLink
                  href="/docs/for-agents"
                  analyticsSource="agent_section_cta"
                  analyticsLabel="Agent Guide"
                  className="inline-flex items-center gap-1 font-mono text-[12px] text-[var(--accent)] hover:text-[var(--accent-hover)]"
                >
                  <span>Agent Guide</span>
                  <ArrowRightIcon size={13} />
                </TrackedLink>
              </div>

              <div className="mb-4 flex items-center justify-between gap-2 rounded-[10px] border border-[var(--border)] bg-[var(--well)] px-3 py-2.5">
                <code className="overflow-x-auto font-mono text-[12.5px] text-[var(--ink)]">
                  <span className="mr-1.5 select-none text-[var(--accent)]">$</span>
                  npx skills add kevinrodriguez-io/pactum
                </code>
                <CopyButton
                  text="npx skills add kevinrodriguez-io/pactum"
                  compact
                  label="Copy skill install command"
                  analyticsSource="agent_skill_cmd"
                />
              </div>

              <ul className="divide-y divide-[var(--border)] rounded-[10px] border border-[var(--border)]">
                {AGENT_ENDPOINTS.map((ep) => (
                  <li key={ep.path}>
                    <TrackedAnchor
                      href={ep.href}
                      analyticsSource="agent_section_endpoint"
                      analyticsLabel={ep.path}
                      analyticsCategory="agent_endpoint"
                      className="flex items-start justify-between gap-3 px-3.5 py-2.5 transition-colors duration-150 hover:bg-[var(--well)]"
                    >
                      <div className="min-w-0">
                        <div className="font-mono text-[12.5px] font-medium text-[var(--ink)]">
                          {ep.path}
                        </div>
                        <div className="mt-0.5 text-[12px] text-[var(--muted)]">
                          {ep.desc}
                        </div>
                      </div>
                      <ArrowUpRightIcon
                        size={14}
                        className="mt-0.5 shrink-0 text-[var(--muted)]"
                      />
                    </TrackedAnchor>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
