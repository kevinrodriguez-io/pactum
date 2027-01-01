---
title: For Coding Agents
description: Machine-readable endpoints, the canonical Agent Skill, content negotiation, and pactum's built-in LLM tool schema generator.
section: Start
order: 5
keywords:
  - pactum agent skill
  - llms.txt rust documentation
  - llm tool json schema rust
  - contract_agent_tools_json
  - claude code cursor codex rust skill
  - accept text/markdown docs
---

`pactum` is designed so coding agents (Claude Code, Cursor, Codex, Antigravity, Gemini CLI, OpenCode) author contract crates cleanly on the first pass without leaking IO, breaking wire keys, or skewing FFI versions.

## 1. Install the `pactum` Agent Skills

Install the canonical authoring skill (`pactum`) and/or the BoltFFI `0.33.2` upgrade skill (`pactum-migrate-boltffi`) into your repository (`.agents/skills/`) or globally:

```bash
# Install into the current repository (includes pactum + pactum-migrate-boltffi)
npx skills add kevinrodriguez-io/pactum

# Or install only the BoltFFI migration skill
npx skills add kevinrodriguez-io/pactum --skill pactum-migrate-boltffi

# Or install globally across all projects
npx skills add kevinrodriguez-io/pactum -g
```

Without Node/`npx`, install the exact same embedded skills offline via `cargo-pactum`:

```bash
# Writes `.agents/skills/pactum/` (add `--claude` for `.claude/skills` symlink)
cargo pactum skill

# Writes `.agents/skills/pactum-migrate-boltffi/` (BoltFFI upgrade playbook)
cargo pactum skill --migration

# Writes both skills (add `--global` for `~/.agents/skills/`)
cargo pactum skill --all
```

> **Note:** `cargo pactum init` installs `.agents/skills/pactum/` automatically unless `--no-skill` is passed, and `cargo pactum check` validates skill frontmatter and structure automatically.

## 2. Machine-Readable Endpoints on This Site

Every page on this documentation site is directly consumable as clean, structured Markdown with zero HTML boilerplate:

| Endpoint | Content-Type | Purpose |
|---|---|---|
| [`/llms.txt`](/llms.txt) | `text/markdown` | Standard `llmstxt.org` index mapping all docs, rules, and skill files |
| [`/llms-full.txt`](/llms-full.txt) | `text/markdown` | Complete concatenated Markdown documentation corpus in one request |
| [`/skill.md`](/skill.md) | `text/markdown` | Canonical `SKILL.md` mirrored byte-for-byte from `.agents/skills/pactum/SKILL.md` |
| [`/migrate-skill.md`](/migrate-skill.md) | `text/markdown` | BoltFFI `0.33.2` migration skill mirrored byte-for-byte from `.agents/skills/pactum-migrate-boltffi/SKILL.md` |
| [`/skill/references/annotations-model.md`](/skill/references/annotations-model.md) | `text/markdown` | Canonical skill reference files (all 10 files available under `/skill/references/<name>`) |
| [`/docs.md`](/docs.md) & `/docs/<slug>.md` | `text/markdown` | Raw Markdown for any individual documentation page (e.g. [`/docs/annotations.md`](/docs/annotations.md)) |
| [`/llms-index.json`](/llms-index.json) | `application/json` | Structured JSON manifest of all doc pages, headings, word counts, and skill references |

### Automatic `Accept: text/markdown` Negotiation

Any agent fetching `/docs` or `/docs/<slug>` with `Accept: text/markdown` automatically receives the raw Markdown document (`Content-Type: text/markdown; charset=utf-8`, `Vary: Accept`) without needing to append `.md`:

```bash
curl -L https://raw.githubusercontent.com/kevinrodriguez-io/pactum/main/website/content/docs/annotations.md
```

Every HTML documentation page also advertises its Markdown counterpart via `<link rel="alternate" type="text/markdown" href="/docs/<slug>.md" />` in `<head>`.

## 3. Eight Non-Negotiable Rules for Agents

When working in a `pactum` codebase, agents must uphold these eight invariants:

1. **Contract and logic crates stay free of IO.** No HTTP, WebSocket, database, or async-runtime crates in `*-contract` or `*-logic`. Always verify with `cargo pactum check`. (Host-resolved async traits and `async fn` are allowed because the host runtime drives them.)
2. **Never generate handlers in contract crates.** Author types, `#[norm]`/`#[check]`/`#[constraint]`, `define_rule!`, `#[pactum_rule]`, `#[reply(Type)]`, `pactum::contract!`, `#[pactum::export] pub trait`, and `#[pactum::export] pub [async] fn`. Never add `Controller`, `dispatch`, routers, or `ws_channel`.
3. **Share business logic in Rust instead of duplicating it.** Put pricing/fee/quota calculations, state machines, permission checks, derived UI state, parsers, live draft validators (`pactum::validate_model`), and host-resolved async logic outside `pactum::contract!`.
4. **Scope server-only / client-only checks cleanly.** Use `#[check(server(...))]`, `#[check(client(...))]`, and `#[export(scope(server, resolver = ServerDb, feature = "server"))]` with `cargo pactum bindgen --features server|client`.
5. **Pin BoltFFI crates and CLI exactly** (`boltffi = "=0.33.2"`, `boltffi_cli` `0.33.2`, `@boltffi/runtime@0.33.2`). Pure-Rust dependencies use SemVer ranges locked by `Cargo.lock`.
6. **One reply type per command.** Every variant of a WebSocket command enum requires `#[reply(ReplyType)]` (verified at compile time).
7. **Single `pactum` dependency in contracts & logic crates.** `pactum` re-exports `Model`, `define_rule`, `pactum_rule`, `export`, `async_trait`, `describe`, `contract`, `Error`, `Format`, `validate_model`, `validate_model_scoped`, and `validate_model_async`.
8. **Export typed `Endpoint` metadata, never router glue.** Annotate HTTP operations with `@ METHOD "/path/{id}" = status` so hosts bind routes from `Endpoint` / `route_of` instead of hardcoding URL strings.

## 4. Generating LLM Tool Schemas from Your Contract

`pactum` also generates structured function/tool definitions directly from your `commands` and `operations` (including `///` doc comments, `$defs`, and deprecation metadata):

```bash
# Emit Agent Tools JSON directly from a contract crate
cargo pactum schema -p bookings-contract --format agent-tools --out tools.json
```

Or call `contract_agent_tools_json()` (plus `*_host` wrappers) from Rust, Python, Node.js, Java, C#, Swift, or Kotlin.

## 5. Copyable Prompt Snippet for Any Coding Agent

Paste this into your agent instructions (`AGENTS.md`, `CLAUDE.md`, `.cursorrules`, or chat prompt) when onboarding a repository:

```markdown
This repository uses `pactum` (v0.8.0) for transport-free Rust contracts and shared pure business logic.
Before editing contracts or adding endpoints/commands/rules, read `/skill.md` (or `.agents/skills/pactum/SKILL.md`).
Keep `*-contract` and `*-logic` crates strictly free of IO, databases, async runtimes, and router/handler glue.
After every contract edit, run `cargo test --workspace && cargo pactum check` and regenerate bindings with `cargo pactum bindgen`.
```
