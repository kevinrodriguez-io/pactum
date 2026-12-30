import React from "react";
import { TrackedLink } from "@/components/analytics/tracked-link";
import { ArrowRightIcon } from "@/components/icons";

export interface FaqEntry {
  question: string;
  answer: string;
  docHref: string;
  docLabel: string;
}

export const LANDING_FAQS: FaqEntry[] = [
  {
    question:
      "How do I share validation and business logic between a backend and web/mobile clients without duplicating code?",
    answer:
      "Put wire models, Zod-style normalization and validation rules (define_rule!, #[norm], #[check], #[constraint]), and pure deterministic functions (#[pactum::export] pub fn) in one zero-IO Rust crate. pactum compiles identical codecs, schemas, and domain functions via BoltFFI for Rust, Browser & Node.js WASM, Swift, Kotlin, Java, Python, and C#.",
    docHref: "/docs/business-logic",
    docLabel: "Shared Business Logic",
  },
  {
    question: "Is pactum a Zod alternative for Rust?",
    answer:
      "For wire contracts and shared rules, yes. pactum provides composable normalization (trim, lowercase, clamp) and validation checks (email, phone, uuid, semver, hostname, ranges, uniqueness, cross-field constraints) with camelCase serde wire-key FieldIssue errors, JSON Schema Draft 2020-12, OpenAPI 3.1, and TypeScript declarations.",
    docHref: "/docs/annotations",
    docLabel: "Models, Rules & Validation",
  },
  {
    question: "Do browser or TypeScript clients have to download WebAssembly?",
    answer:
      "No. Frontends choose per app: use BoltFFI WASM for offline client-side validation and shared Rust business logic, or run cargo pactum ts --client with the zero-dependency pactum-client npm package for a zero-WASM typed HTTP and WebSocket client (or consume /openapi.json directly).",
    docHref: "/docs/clients",
    docLabel: "Client Tracks",
  },
  {
    question:
      "How does pactum compare to Protobuf/gRPC, OpenAPI Generator, tRPC, or hand-rolled FFI?",
    answer:
      "Protobuf and OpenAPI Generator emit static DTOs without shared executable business logic or normalization pipelines; tRPC is TypeScript-only; hand-rolled FFI requires maintaining separate bindings and Node mirror structs. pactum combines MessagePack + JSON codecs, executable domain logic, typed multi-framework routes, unified BoltFFI bindings (including Browser + Node.js from one WASM surface), and CI breaking-change diffs in one workflow.",
    docHref: "/docs/why-pactum",
    docLabel: "Why pactum & Comparisons",
  },
  {
    question:
      "How can contracts run database uniqueness or policy checks without pulling Tokio or SQL into the contract crate?",
    answer:
      "Declare an async resolver trait with #[export] pub trait UserStore and attach resolve(server::email_available) under scope(server, resolver = UserStore, feature = \"server\"). The contract stays 100% IO-free and Tokio-free while FastAPI, Axum, Node.js, Swift, or Kotlin drive the future on their own runtime.",
    docHref: "/docs/scopes-and-async",
    docLabel: "Scoped & Async Validation",
  },
  {
    question: "How does pactum support AI coding agents and LLM tool calling?",
    answer:
      "pactum ships an official Agent Skill (npx skills add kevinrodriguez-io/pactum or offline cargo pactum skill), serves machine-readable Markdown docs at /llms.txt, /llms-full.txt, /skill.md, and via Accept: text/markdown, and generates LLM tool schemas directly from your contract with contract_agent_tools_json().",
    docHref: "/docs/for-agents",
    docLabel: "For Coding Agents",
  },
];

export function UseCasesSection() {
  return (
    <section className="border-t border-[var(--border)] bg-[var(--well)]/45">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="grid grid-cols-1 gap-10 lg:grid-cols-12 lg:gap-12">
          <div className="lg:col-span-4">
            <div className="lg:sticky lg:top-24">
              <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2rem]">
                Common engineering questions &amp; trade-offs.
              </h2>
              <p className="mt-3 text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
                Direct answers on how pactum fits alongside Protobuf, OpenAPI,
                tRPC, Zod, and custom FFI setups.
              </p>
              <TrackedLink
                href="/docs/why-pactum"
                analyticsSource="use_cases_cta"
                analyticsLabel="Read full comparison"
                className="tactile mt-6 inline-flex h-10 items-center gap-2 rounded-[10px] bg-[var(--surface)] px-4 text-[13.5px] font-medium text-[var(--ink)] shadow-[var(--shadow-card)] hover:bg-[var(--well)]"
              >
                <span>Read full comparison</span>
                <ArrowRightIcon size={14} />
              </TrackedLink>
            </div>
          </div>

          <dl className="divide-y divide-[var(--border)] border-t border-b border-[var(--border)] lg:col-span-8">
            {LANDING_FAQS.map((item) => (
              <div key={item.question} className="py-6">
                <dt className="text-[15.5px] leading-[1.4] font-semibold tracking-[-0.015em] text-[var(--ink)] [text-wrap:balance]">
                  {item.question}
                </dt>
                <dd className="mt-2.5 text-[14.5px] leading-[1.68] text-[var(--ink-secondary)] [text-wrap:pretty]">
                  <p>{item.answer}</p>
                  <TrackedLink
                    href={item.docHref}
                    analyticsSource="faq_doc_link"
                    analyticsLabel={item.docLabel}
                    className="mt-2.5 inline-flex items-center gap-1 font-mono text-[12px] text-[var(--accent)] hover:text-[var(--accent-hover)]"
                  >
                    <span>{item.docLabel}</span>
                    <ArrowRightIcon size={12} />
                  </TrackedLink>
                </dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </section>
  );
}
