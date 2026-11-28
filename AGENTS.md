# Agent instructions

This repository contains **wire**, a transport-free Rust contract and shared business-logic library plus an agent skill for authoring contracts and pure domain logic.

The skill lives in `.agents/skills/wire/`. Its `SKILL.md` is the entry point; detailed material is in `references/`.

## Working in this repo

- The canonical skill content is `.agents/skills/` — edit it there and nowhere else.
- `.claude/skills` is a pointer to `.agents/skills` so Claude Code and Grok can discover the skill. Never edit content through the pointer.
- `CLAUDE.md` is a one-line import of this file. Keep it that way.
- `SKILL.md` frontmatter must use only the six Agent Skills spec fields (`name`, `description`, `license`, `compatibility`, `metadata`, `allowed-tools`). Vendor extensions such as `paths`, `when_to_use`, or `argument-hint` cause hard errors on Anthropic's upload path.
- Keep `SKILL.md` under 500 lines and keep every file reference one level deep from the skill root.
- `name` in `SKILL.md` must exactly match its parent directory name.
- Keep both `*-contract` and `*-logic` crates free of IO, databases, async runtimes, and router/handler glue (`Controller`, `dispatch`, `ws_channel`). Export shared pure business rules outside `wire::contract!` via `#[wire::export]` (recommended when Node.js NAPI, feature-gated `uniffi`, or `WireError` bridging is in scope) or direct `#[uniffi::export]` (or `#[cfg_attr(feature = "uniffi", ::uniffi::export)]`) for UniFFI-only crates.

## Verifying a change

```bash
cargo test --workspace
cargo run -p wire-cli -- check
skills-ref validate .agents/skills/wire   # if skills-ref is available
```
