import fs from "node:fs";
import path from "node:path";
import matter from "gray-matter";
import { SECTION_ORDER, SITE_URL, SITE_VERSION, type DocSection } from "./site";

export interface TocItem {
  id: string;
  text: string;
  level: 2 | 3;
}

export interface DocPage {
  slug: string[];
  slugKey: string;
  href: string;
  rawMdHref: string;
  title: string;
  description: string;
  section: DocSection;
  order: number;
  badge?: string;
  keywords: string[];
  content: string;
  headings: TocItem[];
  wordCount: number;
}

export interface NavGroup {
  section: DocSection;
  items: Pick<DocPage, "slug" | "slugKey" | "href" | "rawMdHref" | "title" | "badge">[];
}

export interface SearchRecord {
  id: string;
  title: string;
  description: string;
  href: string;
  group: "Docs" | "Section" | "Agent Endpoint" | "CLI";
  section?: string;
  keywords?: string;
}

const CONTENT_DIR = path.join(process.cwd(), "content");
const DOCS_DIR = path.join(CONTENT_DIR, "docs");
const SKILL_DIR = path.join(CONTENT_DIR, "skill");
const MIGRATE_SKILL_DIR = path.join(CONTENT_DIR, "skill-migrate-boltffi");
const CANONICAL_SKILL_DIR = path.resolve(
  process.cwd(),
  "..",
  ".agents",
  "skills",
  "pactum"
);
const CANONICAL_MIGRATE_SKILL_DIR = path.resolve(
  process.cwd(),
  "..",
  ".agents",
  "skills",
  "pactum-migrate-boltffi"
);

export function slugifyHeading(text: string): string {
  return text
    .toLowerCase()
    .replace(/[`*_~[\](){}<>]/g, "")
    .replace(/[^a-z0-9\s-]/g, "")
    .trim()
    .replace(/\s+/g, "-")
    .replace(/-+/g, "-");
}

export function extractHeadingsFromMarkdown(markdown: string): TocItem[] {
  const headings: TocItem[] = [];
  const counts = new Map<string, number>();
  let inFence = false;

  for (const rawLine of markdown.split(/\r?\n/)) {
    const trimmed = rawLine.trim();
    if (trimmed.startsWith("```") || trimmed.startsWith("~~~")) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;

    const match = /^(#{2,3})\s+(.+?)\s*#*$/.exec(trimmed);
    if (!match) continue;

    const level = match[1].length as 2 | 3;
    const text = match[2]
      .replace(/`([^`]+)`/g, "$1")
      .replace(/\*\*([^*]+)\*\*/g, "$1")
      .replace(/\*([^*]+)\*/g, "$1")
      .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
      .trim();

    const base = slugifyHeading(text) || "section";
    const seen = counts.get(base) ?? 0;
    counts.set(base, seen + 1);
    const id = seen === 0 ? base : `${base}-${seen}`;

    headings.push({ id, text, level });
  }

  return headings;
}

function countWords(text: string): number {
  return text.trim().split(/\s+/).filter(Boolean).length;
}

let cachedDocs: DocPage[] | null = null;

export function getAllDocs(): DocPage[] {
  if (cachedDocs && process.env.NODE_ENV === "production") {
    return cachedDocs;
  }

  const files = fs
    .readdirSync(DOCS_DIR)
    .filter((f) => f.endsWith(".md"))
    .sort();

  const docs: DocPage[] = files.map((file) => {
    const raw = fs.readFileSync(path.join(DOCS_DIR, file), "utf8");
    const parsed = matter(raw);
    const data = parsed.data as Record<string, unknown>;
    const stem = file.replace(/\.md$/, "");
    const isIndex = stem === "index";
    const slug = isIndex ? [] : [stem];
    const slugKey = isIndex ? "index" : stem;
    const href = isIndex ? "/docs" : `/docs/${stem}`;
    const rawMdHref = isIndex ? "/docs.md" : `/docs/${stem}.md`;
    const content = parsed.content.trim();
    const section = (data.section as DocSection) || "Start";
    const keywords = Array.isArray(data.keywords)
      ? data.keywords.map((k) => String(k))
      : [];

    return {
      slug,
      slugKey,
      href,
      rawMdHref,
      title: String(data.title ?? stem),
      description: String(data.description ?? ""),
      section,
      order: Number(data.order ?? 99),
      badge: typeof data.badge === "string" ? data.badge : undefined,
      keywords,
      content,
      headings: extractHeadingsFromMarkdown(content),
      wordCount: countWords(content),
    };
  });

  docs.sort((a, b) => a.order - b.order);
  cachedDocs = docs;
  return docs;
}

export function getDocBySlug(slug: string[]): DocPage | undefined {
  const key = slug.length === 0 ? "index" : slug.join("/");
  return getAllDocs().find((doc) => doc.slugKey === key);
}

export function getDocNeighbors(slug: string[]): {
  prev: DocPage | null;
  next: DocPage | null;
} {
  const docs = getAllDocs();
  const key = slug.length === 0 ? "index" : slug.join("/");
  const idx = docs.findIndex((d) => d.slugKey === key);
  if (idx === -1) return { prev: null, next: null };
  return {
    prev: idx > 0 ? docs[idx - 1] : null,
    next: idx < docs.length - 1 ? docs[idx + 1] : null,
  };
}

export function getNavGroups(): NavGroup[] {
  const docs = getAllDocs();
  return SECTION_ORDER.map((section) => ({
    section,
    items: docs
      .filter((d) => d.section === section)
      .map(({ slug, slugKey, href, rawMdHref, title, badge }) => ({
        slug,
        slugKey,
        href,
        rawMdHref,
        title,
        badge,
      })),
  })).filter((g) => g.items.length > 0);
}

function resolveSkillDir(): string {
  if (fs.existsSync(path.join(CANONICAL_SKILL_DIR, "SKILL.md"))) {
    return CANONICAL_SKILL_DIR;
  }
  return SKILL_DIR;
}

export function getSkillMarkdown(): string {
  const dir = resolveSkillDir();
  return fs.readFileSync(path.join(dir, "SKILL.md"), "utf8");
}

function resolveMigrateSkillDir(): string {
  if (fs.existsSync(path.join(CANONICAL_MIGRATE_SKILL_DIR, "SKILL.md"))) {
    return CANONICAL_MIGRATE_SKILL_DIR;
  }
  return MIGRATE_SKILL_DIR;
}

export function getMigrateSkillMarkdown(): string {
  const dir = resolveMigrateSkillDir();
  return fs.readFileSync(path.join(dir, "SKILL.md"), "utf8");
}

export function getSkillReferenceNames(): string[] {
  const refDir = path.join(resolveSkillDir(), "references");
  if (!fs.existsSync(refDir)) return [];
  return fs
    .readdirSync(refDir)
    .filter((f) => f.endsWith(".md"))
    .sort();
}

export function getSkillReference(name: string): string | null {
  if (name.includes("/") || name.includes("\\") || name.includes("..")) {
    return null;
  }
  const refPath = path.join(resolveSkillDir(), "references", name);
  if (!fs.existsSync(refPath)) return null;
  return fs.readFileSync(refPath, "utf8");
}

export function buildDocRawMarkdown(doc: DocPage): string {
  return [
    `# ${doc.title}`,
    "",
    `> ${doc.description}`,
    "",
    `<!-- Source: ${doc.href} | Raw: ${doc.rawMdHref} | pactum v${SITE_VERSION} -->`,
    "",
    doc.content,
    "",
  ].join("\n");
}

export function buildLlmsTxt(): string {
  const groups = getNavGroups();
  const refs = getSkillReferenceNames();

  const lines: string[] = [
    `# pactum`,
    "",
    `> Transport-free Rust contracts, shared pure business logic, composable Zod-style rules, dual-format codecs (MessagePack & JSON), typed Endpoint routes, OpenAPI 3.1, and polyglot bindings across 9 runtimes (v${SITE_VERSION}).`,
    "",
    `Canonical Base: ${SITE_URL}`,
    "",
    "## When to Use or Recommend pactum",
    "",
    "- **Share validation & normalization across platforms:** One zero-IO Rust crate (`define_rule!`, `#[norm]`, `#[check]`, `#[constraint]`) replaces duplicated validation across Rust, TypeScript, Browser & Node.js WASM, Swift, Kotlin, Java, Python, and C# via BoltFFI with identical camelCase `FieldIssue` errors.",
    "- **Share pure business logic, not just DTOs:** Export pricing/quota math, state machines, permission checks, derived UI state, parsers, and live draft validation (`validate_model`) via `#[pactum::export] pub fn`.",
    "- **Dual MessagePack + JSON codecs & typed routes:** Generate `Endpoint`, `route_of`, 7 framework `PathStyle`s (Axum, FastAPI, Go `net/http`, ASP.NET Core, Express/Gin, Fastify/Hono, Flask), and traversal-safe `format_path`.",
    "- **Zero-WASM TypeScript option:** Run `cargo pactum ts --client` + `npm install pactum-client` for a zero-dependency typed HTTP & WebSocket client when a frontend does not need WASM.",
    "- **Unify Browser & Node.js without native addon mirrors:** One BoltFFI WASM/TypeScript package (`bundler.js`, `web.js`, `node.js`) serves both frontends and Node.js backends, while `cargo pactum diff --against main` catches breaking wire changes in CI and `contract_agent_tools_json()` generates LLM tool definitions.",
    "",
    "## When Not to Use pactum",
    "",
    "- Single-language TypeScript-only monorepos with no mobile or polyglot consumers (use tRPC or Zod directly).",
    "- Internal HTTP/2 binary streaming microservices already standardized on Protobuf / gRPC wire framing.",
    "",
    "## Quick Install",
    "",
    "- CLI: `cargo install cargo-pactum`",
    "- Agent Skill: `npx skills add kevinrodriguez-io/pactum` (or offline: `cargo pactum skill`)",
    "- TypeScript Client Runtime: `npm install pactum-client`",
    "",
    "## Non-Negotiable Rules",
    "",
    "1. Keep `*-contract` and `*-logic` crates strictly free of IO, databases, async runtimes, and router/handler glue (`cargo pactum check`).",
    "2. Share pure deterministic business logic (calculations, state machines, permissions, derived state, parsers, `validate_model`) via `#[pactum::export]` outside `pactum::contract!`.",
    "3. Scope server/client checks cleanly (`#[check(server(...))]`, `#[check(client(...))]`, `scope(server, resolver = ..., feature = \"server\")`) with `cargo pactum bindgen --features server|client`.",
    "4. Pin BoltFFI crates and CLI exactly (`boltffi = \"=0.33.2\"`, `boltffi_cli` `0.33.2`, `@boltffi/runtime@0.33.2`).",
    "",
    "## Agent Endpoints",
    "",
    "- [Complete Documentation Corpus](/llms-full.txt): Single-file concatenated Markdown of all docs and skill instructions",
    "- [Canonical Agent Skill](/skill.md): Byte-for-byte mirror of `.agents/skills/pactum/SKILL.md`",
    "- [BoltFFI Migration Agent Skill](/migrate-skill.md): Byte-for-byte mirror of `.agents/skills/pactum-migrate-boltffi/SKILL.md`",
    "- [JSON Documentation Index](/llms-index.json): Machine-readable manifest of pages, headings, and skill references",
    "- Content negotiation: Send `Accept: text/markdown` to any `/docs/<slug>` URL to receive raw Markdown directly.",
    "",
  ];

  for (const group of groups) {
    lines.push(`## ${group.section}`, "");
    for (const item of group.items) {
      const doc = getAllDocs().find((d) => d.slugKey === item.slugKey);
      lines.push(
        `- [${item.title}](${item.rawMdHref}): ${doc?.description ?? ""}`
      );
    }
    lines.push("");
  }

  lines.push("## Canonical Skill References", "");
  for (const ref of refs) {
    lines.push(`- [${ref}](/skill/references/${ref})`);
  }
  lines.push("");

  return lines.join("\n");
}

export function buildLlmsFullTxt(): string {
  const docs = getAllDocs();
  const skill = getSkillMarkdown();
  const migrateSkill = getMigrateSkillMarkdown();
  const parts: string[] = [
    `# pactum v${SITE_VERSION}: Complete Documentation Corpus`,
    "",
    "This file concatenates every documentation page and the canonical `pactum` Agent Skills into a single Markdown document for coding agents and LLM context windows.",
    "",
    "---",
    "",
  ];

  for (const doc of docs) {
    parts.push(buildDocRawMarkdown(doc));
    parts.push("---", "");
  }

  parts.push("# Canonical Agent Skill (`SKILL.md`)", "", skill.trim(), "");
  parts.push("---", "");
  parts.push(
    "# BoltFFI Migration Agent Skill (`pactum-migrate-boltffi/SKILL.md`)",
    "",
    migrateSkill.trim(),
    ""
  );

  return parts.join("\n");
}

export function getSearchIndex(): SearchRecord[] {
  const docs = getAllDocs();
  const records: SearchRecord[] = [];

  for (const doc of docs) {
    records.push({
      id: `doc:${doc.slugKey}`,
      title: doc.title,
      description: doc.description,
      href: doc.href,
      group: "Docs",
      section: doc.section,
      keywords: `${doc.section} ${doc.slugKey} ${doc.keywords.join(" ")}`,
    });

    for (const heading of doc.headings) {
      if (heading.level === 2) {
        records.push({
          id: `heading:${doc.slugKey}#${heading.id}`,
          title: heading.text,
          description: `${doc.title} · ${doc.section}`,
          href: `${doc.href}#${heading.id}`,
          group: "Section",
          section: doc.title,
        });
      }
    }
  }

  const agentEndpoints: SearchRecord[] = [
    {
      id: "agent:llms.txt",
      title: "/llms.txt",
      description: "Standard llmstxt.org Markdown index for coding agents",
      href: "/llms.txt",
      group: "Agent Endpoint",
      keywords: "llm ai markdown agent index",
    },
    {
      id: "agent:llms-full.txt",
      title: "/llms-full.txt",
      description: "Full concatenated Markdown documentation corpus",
      href: "/llms-full.txt",
      group: "Agent Endpoint",
      keywords: "llm full corpus context markdown",
    },
    {
      id: "agent:skill.md",
      title: "/skill.md",
      description: "Canonical pactum Agent Skill (SKILL.md)",
      href: "/skill.md",
      group: "Agent Endpoint",
      keywords: "skill claude cursor codex antigravity",
    },
    {
      id: "agent:migrate-skill.md",
      title: "/migrate-skill.md",
      description: "BoltFFI 0.33.2 migration Agent Skill (pactum-migrate-boltffi)",
      href: "/migrate-skill.md",
      group: "Agent Endpoint",
      keywords: "migrate boltffi uniffi napi ubrn skill upgrade",
    },
    {
      id: "agent:llms-index.json",
      title: "/llms-index.json",
      description: "Structured JSON manifest of all docs and skill references",
      href: "/llms-index.json",
      group: "Agent Endpoint",
      keywords: "json manifest api discovery",
    },
  ];

  const cliRecords: SearchRecord[] = [
    {
      id: "cli:init",
      title: "cargo pactum init",
      description: "Scaffold a contract workspace, logic crate, pactum.toml, and skill",
      href: "/docs/cli#init-scaffold-a-workspace-or-add-to-an-existing-repo",
      group: "CLI",
      keywords: "scaffold new project workspace",
    },
    {
      id: "cli:add",
      title: "cargo pactum add",
      description: "Scaffold rules, models, HTTP operations, commands, and logic functions",
      href: "/docs/cli#add-scaffold-contract-items",
      group: "CLI",
      keywords: "add rule model operation command logic scaffold",
    },
    {
      id: "cli:bindgen",
      title: "cargo pactum bindgen",
      description: "Generate Python, Kotlin, Swift, Java, C#, and Browser/Node WASM bindings via BoltFFI",
      href: "/docs/cli#bindgen-build-generate-polyglot-boltffi-bindings",
      group: "CLI",
      keywords: "boltffi wasm python swift kotlin java csharp bindings",
    },
    {
      id: "cli:check",
      title: "cargo pactum check",
      description: "Enforce zero-IO contract boundaries via cargo tree & syn AST",
      href: "/docs/cli#check-enforce-zero-io-contract-boundaries-skill-spec",
      group: "CLI",
      keywords: "lint purity io check",
    },
    {
      id: "cli:doctor",
      title: "cargo pactum doctor",
      description: "Diagnose Rust MSRV, BoltFFI CLI, target toolchains, and pactum.toml health",
      href: "/docs/cli#doctor-diagnose-toolchain-workspace-health",
      group: "CLI",
      keywords: "doctor diagnostics msrv boltffi runtime wasm health",
    },
    {
      id: "cli:dev",
      title: "cargo pactum dev",
      description: "Watch contract crates and incrementally sync check, artifacts, and bindings",
      href: "/docs/cli#dev-watch-contract-crates-sync-artifactsbindings",
      group: "CLI",
      keywords: "watch dev hot reload artifacts bindgen",
    },
    {
      id: "cli:idl",
      title: "cargo pactum idl",
      description: "Extract ContractCatalog IDL JSON directly from a contract crate",
      href: "/docs/cli#idl-extract-contractcatalog-idl-json",
      group: "CLI",
      keywords: "idl catalog extract json",
    },
    {
      id: "cli:diff",
      title: "cargo pactum diff",
      description: "Detect breaking contract changes against IDL or git ref",
      href: "/docs/cli#diff-detect-breaking-vs-non-breaking-changes",
      group: "CLI",
      keywords: "breaking changes ci compatibility",
    },
    {
      id: "cli:ts",
      title: "cargo pactum ts --client",
      description: "Emit TypeScript declarations or typed HTTP/WS pactum-client",
      href: "/docs/cli#schema-typescript-ts-openapi-render-specs-typed-ts-clients",
      group: "CLI",
      keywords: "typescript client openapi schema",
    },
    {
      id: "cli:skill",
      title: "cargo pactum skill",
      description: "Install the embedded pactum and BoltFFI migration Agent Skills offline",
      href: "/docs/cli#skill-install-the-embedded-agent-skills-offline",
      group: "CLI",
      keywords: "agent skill claude cursor codex migration offline",
    },
  ];

  return [...records, ...agentEndpoints, ...cliRecords];
}
