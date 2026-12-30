import React from "react";

const GUARANTEES = [
  {
    num: "01",
    title: "Hard zero-IO boundary enforced in CI",
    detail:
      "`cargo pactum check` inspects default and optional feature dependency trees plus `syn` ASTs across `*-contract` and `*-logic` crates, banning HTTP routers, DB drivers, async runtimes, `std::{fs,net,process,env}`, `std::os::*`, and `include*!` embeds.",
  },
  {
    num: "02",
    title: "Share real business logic, not just DTOs",
    detail:
      "Export pricing/quota calculations, state-machine transitions (`allowed_next_columns`), eligibility checks, URL/text parsers, and zero-serialization draft validation (`validate_model`) via `#[pactum::export] pub fn`.",
  },
  {
    num: "03",
    title: "Host-resolved async without Tokio in contracts",
    detail:
      "Declare `#[export] pub trait` resolvers and `scope(server, resolver = ..., feature = \"server\")`. Each `async fn` runs on the caller's executor (FastAPI asyncio, Axum Tokio, Node Promise, Swift async/await) while client builds strip server traits.",
  },
  {
    num: "04",
    title: "Schema evolution gated by `cargo pactum diff`",
    detail:
      "Compare live crates or IDL JSON against any git branch or tag (`cargo pactum diff --against main`). Tightened bounds, renamed wire keys, HTTP status changes, and `flatten` toggles exit 1 in CI.",
  },
];

export function ArchitectureSection() {
  return (
    <section className="border-b border-[var(--border)] bg-[var(--ground)]">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="grid grid-cols-1 gap-12 lg:grid-cols-12 lg:gap-10">
          {/* Left: Architectural Flow Diagram */}
          <div className="lg:col-span-6">
            <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.1rem]">
              Strict separation between domain truth and runtime IO.
            </h2>
            <p className="mt-3 max-w-[52ch] text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
              Rust owns wire shapes, invariants, and deterministic logic. Hosts
              own routing, auth, and persistence. Clients own native UI and
              transport.
            </p>

            <div className="mt-8 space-y-3">
              {/* Layer 1 */}
              <div className="rounded-[14px] border border-[var(--accent)]/40 bg-[var(--surface)] p-4 shadow-[var(--shadow-card)]">
                <div className="flex items-center justify-between gap-2">
                  <span className="font-mono text-[11.5px] font-semibold tracking-[0.04em] text-[var(--accent)] uppercase">
                    01 · Rust Core (Zero IO)
                  </span>
                  <span className="font-mono text-[11px] text-[var(--muted)]">
                    *-logic · *-contract
                  </span>
                </div>
                <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-3">
                  <div className="rounded-[9px] border border-[var(--border)] bg-[var(--well)] p-2.5">
                    <div className="text-[12.5px] font-semibold text-[var(--ink)]">
                      Models &amp; Rules
                    </div>
                    <div className="mt-0.5 font-mono text-[11px] text-[var(--muted)]">
                      define_rule! · #[norm]
                    </div>
                  </div>
                  <div className="rounded-[9px] border border-[var(--border)] bg-[var(--well)] p-2.5">
                    <div className="text-[12.5px] font-semibold text-[var(--ink)]">
                      Pure Logic
                    </div>
                    <div className="mt-0.5 font-mono text-[11px] text-[var(--muted)]">
                      #[export] pub fn
                    </div>
                  </div>
                  <div className="rounded-[9px] border border-[var(--border)] bg-[var(--well)] p-2.5">
                    <div className="text-[12.5px] font-semibold text-[var(--ink)]">
                      Codecs &amp; Specs
                    </div>
                    <div className="mt-0.5 font-mono text-[11px] text-[var(--muted)]">
                      MsgPack · OpenAPI
                    </div>
                  </div>
                </div>
              </div>

              {/* Boundary marker */}
              <div className="flex items-center gap-3 px-2 font-mono text-[11px] text-[var(--muted)]">
                <span className="h-px flex-1 border-t border-dashed border-[var(--border-strong)]" />
                <span>hard boundary · cargo pactum check</span>
                <span className="h-px flex-1 border-t border-dashed border-[var(--border-strong)]" />
              </div>

              {/* Layer 2 & 3 */}
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <div className="rounded-[14px] bg-[var(--surface)] p-4 shadow-[var(--shadow-card)]">
                  <div className="font-mono text-[11.5px] font-semibold tracking-[0.04em] text-[var(--ink)] uppercase">
                    02 · Server Hosts
                  </div>
                  <p className="mt-1 text-[12px] text-[var(--muted)]">
                    Routing · Auth · Databases
                  </p>
                  <ul className="mt-3 space-y-1.5 font-mono text-[12px] text-[var(--ink-secondary)]">
                    <li>Rust: Axum</li>
                    <li>Python: FastAPI (BoltFFI)</li>
                    <li>Java: JVM (BoltFFI)</li>
                    <li>C#: ASP.NET Core (BoltFFI)</li>
                    <li>Node.js: BoltFFI WASM</li>
                  </ul>
                </div>

                <div className="rounded-[14px] bg-[var(--surface)] p-4 shadow-[var(--shadow-card)]">
                  <div className="font-mono text-[11.5px] font-semibold tracking-[0.04em] text-[var(--ink)] uppercase">
                    03 · Client Apps
                  </div>
                  <p className="mt-1 text-[12px] text-[var(--muted)]">
                    Local checks · Shared logic · HTTP/WS
                  </p>
                  <ul className="mt-3 space-y-1.5 font-mono text-[12px] text-[var(--ink-secondary)]">
                    <li>Browser / React (BoltFFI WASM)</li>
                    <li>Swift: iOS / macOS (BoltFFI)</li>
                    <li>Kotlin: Android / JVM (BoltFFI)</li>
                    <li>TypeScript (pactum-client)</li>
                    <li className="text-[var(--muted)]">
                      Zero-WASM: OpenAPI 3.1
                    </li>
                  </ul>
                </div>
              </div>
            </div>
          </div>

          {/* Right: Numbered typographic ledger */}
          <div className="lg:col-span-6 lg:pt-2">
            <dl className="divide-y divide-[var(--border)] border-t border-b border-[var(--border)]">
              {GUARANTEES.map((item) => (
                <div
                  key={item.num}
                  className="grid grid-cols-1 gap-2 py-5 sm:grid-cols-12 sm:gap-4"
                >
                  <dt className="font-mono text-[12px] font-medium text-[var(--accent)] [font-variant-numeric:tabular-nums] sm:col-span-2 sm:pt-0.5">
                    {item.num}
                  </dt>
                  <dd className="sm:col-span-10">
                    <h3 className="text-[15.5px] font-semibold tracking-[-0.015em] text-[var(--ink)]">
                      {item.title}
                    </h3>
                    <p className="mt-1.5 text-[14px] leading-[1.65] text-[var(--ink-secondary)] [text-wrap:pretty]">
                      {item.detail}
                    </p>
                  </dd>
                </div>
              ))}
            </dl>
          </div>
        </div>
      </div>
    </section>
  );
}
