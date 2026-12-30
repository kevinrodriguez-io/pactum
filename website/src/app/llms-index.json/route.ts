import { getAllDocs, getSkillReferenceNames } from "@/lib/docs";
import {
  GITHUB_URL,
  SITE_KEYWORDS,
  SITE_NAME,
  SITE_TAGLINE,
  SITE_URL,
  SITE_VERSION,
  TARGET_RUNTIMES,
} from "@/lib/site";

export const dynamic = "force-static";

export function GET() {
  const docs = getAllDocs();
  const skillReferences = getSkillReferenceNames();

  const payload = {
    name: SITE_NAME,
    version: SITE_VERSION,
    description: SITE_TAGLINE,
    repository: GITHUB_URL,
    siteUrl: SITE_URL,
    license: "Apache-2.0",
    keywords: SITE_KEYWORDS,
    targetRuntimes: TARGET_RUNTIMES,
    comparedAgainst: [
      "Protobuf / gRPC",
      "OpenAPI Generator",
      "tRPC",
      "Zod / JSON Schema",
      "Hand-rolled FFI + separate Node native addons",
    ],
    problemsSolved: [
      {
        problem: "Duplicated validation and normalization rules across backend and frontend/mobile",
        solution: "Two-phase Normalize -> Validate pipeline with define_rule!, #[norm], #[check], and #[constraint] in one zero-IO Rust crate.",
        docUrl: "/docs/annotations.md",
      },
      {
        problem: "Business logic drifting across Swift, Kotlin, Java, TypeScript, Python, C#, and Node.js",
        solution: "Export deterministic calculations, state machines, permissions, parsers, and validate_model via #[pactum::export] pub fn.",
        docUrl: "/docs/business-logic.md",
      },
      {
        problem: "Hardcoded route strings and path-traversal bugs across frameworks",
        solution: "Compile-time validated Endpoint descriptors, route_of, 7 PactumPathStyle presets, and traversal-safe format_path.",
        docUrl: "/docs/hosts.md",
      },
      {
        problem: "Maintaining parallel Browser WASM and native Node.js addon mirror structs",
        solution: "One BoltFFI WASM/TypeScript package serves both browsers (bundler/web) and Node.js (node.js) with typed discriminated unions and zero mirror structs.",
        docUrl: "/docs/existing-rust-cores.md",
      },
      {
        problem: "Wanting typed Rust-to-TypeScript HTTP and WebSocket clients without shipping WASM",
        solution: "cargo pactum ts --client generates thin typed clients backed by zero-dependency pactum-client.",
        docUrl: "/docs/clients.md",
      },
      {
        problem: "Need LLM function/tool schemas derived from the same API contract",
        solution: "contract_agent_tools_json() and cargo pactum schema --format agent-tools emit JSON tool definitions with $defs and docs.",
        docUrl: "/docs/for-agents.md",
      },
    ],
    agentEndpoints: {
      llmsTxt: "/llms.txt",
      llmsFullTxt: "/llms-full.txt",
      skillMd: "/skill.md",
      migrateSkillMd: "/migrate-skill.md",
      indexJson: "/llms-index.json",
      wellKnownLlmsTxt: "/.well-known/llms.txt",
      contentNegotiation:
        "Send `Accept: text/markdown` to `/`, `/docs`, or `/docs/<slug>` to receive raw Markdown directly.",
    },
    install: {
      cli: "cargo install cargo-pactum",
      skill: "npx skills add kevinrodriguez-io/pactum",
      skillOffline: "cargo pactum skill",
      migrateSkill: "npx skills add kevinrodriguez-io/pactum --skill pactum-migrate-boltffi",
      migrateSkillOffline: "cargo pactum skill --migration",
      tsClient: "npm install pactum-client",
    },
    docs: docs.map((doc) => ({
      slug: doc.slugKey,
      title: doc.title,
      section: doc.section,
      description: doc.description,
      keywords: doc.keywords,
      htmlUrl: doc.href,
      markdownUrl: doc.rawMdHref,
      wordCount: doc.wordCount,
      headings: doc.headings,
    })),
    skillReferences: skillReferences.map((name) => ({
      name,
      url: `/skill/references/${name}`,
    })),
  };

  return Response.json(payload, {
    headers: {
      "Cache-Control": "public, max-age=3600, s-maxage=86400",
    },
  });
}
