export const SITE_NAME = "pactum";
export const SITE_VERSION = "0.8.0";
export const SITE_TITLE =
  "pactum: Share Rust Contracts, Validation & Business Logic Across 9 Runtimes";
export const SITE_TAGLINE =
  "Define Zod-style validation, pure business logic, MessagePack/JSON codecs, typed routes, and OpenAPI 3.1 once in zero-IO Rust, then ship to 9 runtimes.";
// Public origin for canonical URLs, sitemap, and Open Graph tags.
// TODO: set NEXT_PUBLIC_SITE_URL to the deployed docs origin when one exists.
// Until then, local Next.js (`http://localhost:3000`) is the fallback.
export const SITE_URL =
  process.env.NEXT_PUBLIC_SITE_URL?.replace(/\/$/, "") ||
  "http://localhost:3000";

export const GITHUB_URL = "https://github.com/kevinrodriguez-io/pactum";
export const CRATES_URL = "https://crates.io/crates/pactum";
export const NPM_URL = "https://www.npmjs.com/package/pactum-client";

export const TARGET_RUNTIMES = [
  "Rust",
  "TypeScript",
  "WebAssembly",
  "Swift",
  "Kotlin",
  "Java",
  "Python",
  "C#",
  "Node.js",
  "OpenAPI 3.1",
] as const;

export const SITE_KEYWORDS = [
  "pactum",
  "rust contract library",
  "share business logic between backend and frontend rust",
  "share validation rules across rust typescript swift kotlin python",
  "zod for rust",
  "zod style validation rust",
  "rust declarative normalization and validation",
  "zero-io rust core",
  "transport-free rust contracts",
  "rust to typescript api client",
  "pactum-client",
  "boltffi wasm browser node bindings",
  "unified browser and nodejs wasm rust",
  "messagepack json dual codec rust",
  "openapi 3.1 rust codegen",
  "json schema draft 2020-12 rust",
  "api breaking change detection ci rust idl diff",
  "typed route metadata axum fastapi go asp.net",
  "host-resolved async validation rust",
  "llm agent tool json schema rust",
  "protobuf grpc alternative json messagepack validation",
  "trpc alternative polyglot backend",
];

export const SECTION_ORDER = [
  "Start",
  "Core Concepts",
  "Hosts & Clients",
  "Reference",
] as const;

export type DocSection = (typeof SECTION_ORDER)[number];
