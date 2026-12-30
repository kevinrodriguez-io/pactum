import React from "react";
import { GITHUB_URL } from "@/lib/site";
import { SectionViewTracker } from "@/components/analytics/section-view-tracker";
import {
  TrackedAnchor,
  TrackedLink,
} from "@/components/analytics/tracked-link";
import { ArrowUpRightIcon } from "@/components/icons";

type SupportState = "native" | "partial" | "none";

interface TargetRow {
  target: string;
  codecs: { state: SupportState; label: string };
  routes: { state: SupportState; label: string };
  rules: { state: SupportState; label: string };
  logic: { state: SupportState; label: string };
  asyncScope: { state: SupportState; label: string };
}

const TARGET_ROWS: TargetRow[] = [
  {
    target: "Rust (rlib)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "Endpoint" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "Native" },
    asyncScope: { state: "native", label: "#[async_trait]" },
  },
  {
    target: "Browser / React (BoltFFI WASM)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "routeOf / formatPath" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "Promise" },
  },
  {
    target: "Node.js (BoltFFI WASM)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "routeOf / formatPath" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "Promise" },
  },
  {
    target: "Swift (iOS / macOS)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "routeOf / formatPath" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "async throws" },
  },
  {
    target: "Kotlin (Android / JVM)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "routeOf / formatPath" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "suspend (direct JNI)" },
  },
  {
    target: "Java (JVM)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "routeOf / formatPath" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "CompletableFuture" },
  },
  {
    target: "Python (CPython C-ext)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "route_of" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "asyncio" },
  },
  {
    target: "C# (.NET)",
    codecs: { state: "native", label: "JSON & MsgPack" },
    routes: { state: "native", label: "RouteOf" },
    rules: { state: "native", label: "Auto" },
    logic: { state: "native", label: "BoltFFI" },
    asyncScope: { state: "native", label: "Task<T>" },
  },
  {
    target: "OpenAPI 3.1 (static spec)",
    codecs: { state: "partial", label: "JSON only" },
    routes: { state: "native", label: "paths + operationId" },
    rules: { state: "partial", label: "Server 422" },
    logic: { state: "none", label: "Not executable" },
    asyncScope: { state: "partial", label: "Server 422 + scope" },
  },
];

const EXAMPLES = [
  {
    name: "peer-chat",
    transport: "WebSocket",
    host: "Node.js (BoltFFI WASM) + SQLite",
    clients: "Kotlin Compose (JNI), SwiftUI",
  },
  {
    name: "todos",
    transport: "HTTP",
    host: "Python FastAPI (BoltFFI C-ext, async server scope) + SQLite",
    clients: "React BoltFFI WASM (client scope)",
  },
  {
    name: "group-chat",
    transport: "HTTP + WS",
    host: "Rust Axum + SQLite",
    clients: "React BoltFFI WASM, Kotlin, SwiftUI",
  },
  {
    name: "bookmarks",
    transport: "HTTP",
    host: "Node.js (BoltFFI WASM, shared with React) + SQLite",
    clients: "React BoltFFI WASM",
  },
  {
    name: "contacts",
    transport: "HTTP + OpenAPI",
    host: "Rust Axum + SQLite",
    clients: "TypeScript pactum-client + OpenAPI",
  },
  {
    name: "kanban",
    transport: "HTTP + WS",
    host: "C# ASP.NET Core (BoltFFI) + kanban-logic + SQLite",
    clients: "React BoltFFI WASM",
  },
];

function StatusCell({ state, label }: { state: SupportState; label: string }) {
  const glyph = state === "native" ? "✅" : state === "partial" ? "⚠️" : "❌";

  return (
    <span className="inline-flex items-center gap-1.5 whitespace-nowrap">
      <span className="text-[12px] leading-none" aria-hidden="true">
        {glyph}
      </span>
      <span
        className={
          state === "none"
            ? "text-[var(--muted)]"
            : "text-[var(--ink-secondary)]"
        }
      >
        {label}
      </span>
    </span>
  );
}

export function CompatibilityMatrix() {
  return (
    <section className="bg-[var(--ground)]">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="mb-8 flex flex-col justify-between gap-4 md:flex-row md:items-end">
          <div className="max-w-2xl">
            <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.1rem]">
              Target Compatibility Matrix
            </h2>
            <p className="mt-2.5 text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
              Eight executable targets run identical Rust codecs, normalization,
              validation, and shared business logic. OpenAPI 3.1 is the only
              static-spec outlier.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-4 font-mono text-[11.5px] text-[var(--muted)]">
            <span className="inline-flex items-center gap-1.5">
              <span aria-hidden="true">✅</span>
              Native
            </span>
            <span className="inline-flex items-center gap-1.5">
              <span aria-hidden="true">⚠️</span>
              Server-side / Partial
            </span>
            <span className="inline-flex items-center gap-1.5">
              <span aria-hidden="true">❌</span>
              Static spec
            </span>
          </div>
        </div>

        <div className="overflow-x-auto rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
          <table className="w-full border-collapse text-left text-[13px] [font-variant-numeric:tabular-nums]">
            <thead>
              <tr className="border-b border-[var(--border)] bg-[var(--well)] text-[12px] font-medium text-[var(--ink)]">
                <th className="px-4 py-3">Target</th>
                <th className="px-4 py-3">Codecs</th>
                <th className="px-4 py-3">Typed Routes</th>
                <th className="px-4 py-3">#[norm] &amp; #[constraint]</th>
                <th className="px-4 py-3">#[export] Logic</th>
                <th className="px-4 py-3">Scoped &amp; Async</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border)]">
              {TARGET_ROWS.map((row) => (
                <tr
                  key={row.target}
                  className="transition-colors duration-100 hover:bg-[var(--well)]/50"
                >
                  <td className="px-4 py-3 font-medium whitespace-nowrap text-[var(--ink)]">
                    {row.target}
                  </td>
                  <td className="px-4 py-3 font-mono text-[12px]">
                    <StatusCell {...row.codecs} />
                  </td>
                  <td className="px-4 py-3 font-mono text-[12px]">
                    <StatusCell {...row.routes} />
                  </td>
                  <td className="px-4 py-3 font-mono text-[12px]">
                    <StatusCell {...row.rules} />
                  </td>
                  <td className="px-4 py-3 font-mono text-[12px]">
                    <StatusCell {...row.logic} />
                  </td>
                  <td className="px-4 py-3 font-mono text-[12px]">
                    <StatusCell {...row.asyncScope} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        {/* Six end-to-end runnable examples */}
        <SectionViewTracker page="home" section="examples_list" className="mt-16">
          <div className="mb-5 flex flex-wrap items-end justify-between gap-4">
            <div>
              <h3 className="text-[1.25rem] font-semibold tracking-[-0.025em] text-[var(--ink)]">
                Six End-to-End Examples in the Repo
              </h3>
              <p className="mt-1 text-[14px] text-[var(--ink-secondary)]">
                Verified continuously by <code className="font-mono text-[12.5px]">scripts/verify-examples.sh</code>.
              </p>
            </div>
            <TrackedLink
              href="/docs/versions-and-examples"
              analyticsSource="compatibility_cta"
              analyticsLabel="Versions & crates"
              className="font-mono text-[12.5px] text-[var(--accent)] hover:text-[var(--accent-hover)]"
            >
              Versions &amp; crates →
            </TrackedLink>
          </div>

          <div className="overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
            <ul className="divide-y divide-[var(--border)]">
              {EXAMPLES.map((ex) => (
                <li key={ex.name}>
                  <TrackedAnchor
                    href={`${GITHUB_URL}/tree/main/examples/${ex.name}`}
                    target="_blank"
                    rel="noopener noreferrer"
                    analyticsSource="examples_list"
                    analyticsLabel={ex.name}
                    analyticsCategory="example"
                    className="grid grid-cols-1 items-center gap-2 px-4 py-3.5 transition-colors duration-150 hover:bg-[var(--well)]/60 sm:grid-cols-12 sm:gap-4"
                  >
                    <span className="font-mono text-[13.5px] font-semibold text-[var(--ink)] sm:col-span-2">
                      {ex.name}
                    </span>
                    <span className="font-mono text-[11.5px] text-[var(--accent)] sm:col-span-2">
                      {ex.transport}
                    </span>
                    <span className="text-[13px] text-[var(--ink-secondary)] sm:col-span-4">
                      {ex.host}
                    </span>
                    <span className="flex items-center justify-between gap-2 text-[13px] text-[var(--muted)] sm:col-span-4">
                      <span>{ex.clients}</span>
                      <ArrowUpRightIcon size={14} className="shrink-0" />
                    </span>
                  </TrackedAnchor>
                </li>
              ))}
            </ul>
          </div>
        </SectionViewTracker>
      </div>
    </section>
  );
}
