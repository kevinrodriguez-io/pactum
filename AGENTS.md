# Agent instructions

This repository contains **pactum**, a transport-free Rust contract and shared business-logic library plus a CLI (`cargo-pactum`) and an agent skill for authoring contracts and pure domain logic.

The skills live in `.agents/skills/pactum/` (contract authoring) and `.agents/skills/pactum-migrate-boltffi/` (BoltFFI `0.33.2` migration). Each skill's `SKILL.md` is the entry point; detailed material lives in `references/`. Embedded copies for `cargo pactum init` / `cargo pactum skill` live in `crates/cargo-pactum/embedded-skill/` and `crates/cargo-pactum/embedded-migrate-skill/` and must stay byte-for-byte identical to `.agents/skills/pactum/` and `.agents/skills/pactum-migrate-boltffi/`.

## Working in this repo

- The canonical skill content is `.agents/skills/`: edit it there first, then sync `crates/cargo-pactum/embedded-skill/` and `crates/cargo-pactum/embedded-migrate-skill/`.
- `.claude/skills` is a pointer to `.agents/skills` so Claude Code and Grok can discover the skill. Never edit content through the pointer.
- `CLAUDE.md` is a one-line import of this file. Keep it that way.
- `SKILL.md` frontmatter must use only the six Agent Skills spec fields (`name`, `description`, `license`, `compatibility`, `metadata`, `allowed-tools`). Vendor extensions such as `paths`, `when_to_use`, or `argument-hint` cause hard errors on Anthropic's upload path.
- Keep `SKILL.md` under 500 lines and keep every file reference one level deep from the skill root.
- `name` in `SKILL.md` must exactly match its parent directory name.
- Keep both `*-contract` and `*-logic` crates free of IO, databases, async runtimes, and router/handler glue (`Controller`, `dispatch`, `ws_channel`). Export any pure deterministic business logic (calculations, state machines, permissions, derived view state, parsers, and validation) outside `pactum::contract!` via `#[pactum::export]` (recommended when feature-gated `boltffi` or `pactum::Error` bridging is in scope) or direct `#[boltffi::export]` (or `#[cfg_attr(feature = "boltffi", ::boltffi::export)]`) so behavior stays consistent across surfaces (Swift, Kotlin, Java, C#, Python, and WASM/TypeScript for both browsers and Node.js). When side-effecting async lookups or DB uniqueness checks are needed, declare host-resolved `#[pactum::export] trait` interfaces and `#[pactum::export] async fn` / declarative `#[check(resolve(...))]` / scoped (`server(...)`, `client(...)`) validators inside `*-contract` (with `feature = "server"` / `"client"` gating where isomorphic targets split builds); the host supplies concrete implementations at runtime so contract/logic crates remain strictly IO-free and runtime-free.

## Verifying a change

```bash
cargo test --workspace
cargo run -p cargo-pactum -- check
skills-ref validate .agents/skills/pactum   # if skills-ref is available
```
