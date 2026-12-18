---
title: CLI Reference (cargo pactum)
description: "Complete command reference for cargo-pactum: init, add, bindgen, skill, check, idl, diff, schema, typescript/ts, openapi, and pactum.toml."
section: Reference
order: 14
keywords:
  - cargo-pactum cli reference
  - cargo pactum check zero-io lint
  - cargo pactum diff --against main
  - cargo pactum bindgen --all pactum.toml
  - cargo pactum ts --client
  - cargo pactum openapi idl schema
---

Install once via `cargo install cargo-pactum`. This installs both `cargo pactum <cmd>` and standalone `pactum <cmd>` with `--help` and `-V` on every subcommand.

## Commands

### `init`: Scaffold a workspace or add to an existing repo

```bash
cargo pactum init [name] [--with-logic] [--targets wasm,node,python,swift,kotlin,go,cs] [--no-skill]
```

- Creates `Cargo.toml`, `contract/`, optional `logic/` (`--with-logic`), `ubrn.config.yaml` (when `wasm` is selected), `bindings-node/` (when `node` is selected), `.agents/skills/pactum/` (unless `--no-skill`), and a ready-to-run `pactum.toml` whenever `--targets` is non-empty.
- Inside an existing Cargo `[workspace]` or `[package]`, adds `crates/<name>-contract` without touching existing crates.

### `add`: Scaffold contract items

```bash
cargo pactum add rule <name>
cargo pactum add model <Name> --fields "id:String,title:String"
cargo pactum add operation <name> --method POST --path "/api/items" --body CreateItemBody --response ItemView --status 201 [--params T] [--query T] [--headers T] [--errors 404,409]
cargo pactum add command <VariantName> --reply <ReplyType> [--fields "id:String"]
cargo pactum add logic <fn_name>
```

### `bindgen`: Build & generate polyglot bindings

```bash
# Single target
cargo pactum bindgen --lang <python|kotlin|swift|wasm|node|go|cs> [--features <csv>] [--out <dir>] [--lib-out <dir>] [--dir <frontend-dir>] [--release] [--no-format]

# Every [[target]] declared in pactum.toml
cargo pactum bindgen --all [--only <csv>]
```

### `check`: Enforce zero-IO contract boundaries & skill spec

```bash
cargo pactum check [--dir <path>] [--skill <dir>] [-p <crate>]...
```

Expands globbed workspace members (honoring `exclude` and optional `pactum.toml` `[check]` overrides), inspects default and non-NAPI feature dependency trees for banned IO/DB/runtime crates, runs `syn` AST checks on `.rs` sources (catching aliased `std::{fs,net,process,env}`, `std::os::*`, `include*!` embeds, `build.rs`, `[lib] path`, `trait Controller`, `fn dispatch`, `fn/mod ws_channel`), and validates `.agents/skills/pactum/` frontmatter.

### `idl`: Extract `ContractCatalog` IDL JSON

```bash
cargo pactum idl [-p <crate>] [--features <csv>] [--out contract.idl.json]
```

Extracts the full `ContractCatalog` JSON directly from a contract crate without requiring a custom binary.

### `diff`: Detect breaking vs non-breaking changes

```bash
# Compare two IDL files (exits 1 on breaking changes)
cargo pactum diff [--refine <type>]... <old.idl.json> <new.idl.json>

# Compare against a git branch, tag, or commit
cargo pactum diff --against <git-ref> [<tracked.idl.json> | -p <crate>]
```

Flags breaking changes including removed/renamed fields, newly required fields, tightened bounds/formats/collection subschemas, HTTP status changes, `#[constraint]` changes, and `flatten` toggles. Reports newly deprecated items as non-breaking.

### `schema`, `typescript` (`ts`), `openapi`: Render specs & typed TS clients

```bash
# Render JSON Schema, Agent Tools, TypeScript, or typed TS client
cargo pactum schema [<idl.json> | -p <crate>] [--format json-schema|agent-tools|typescript|typescript-client] [--out <file>]

# TypeScript declarations (.d.ts) or thin typed HTTP/WS client backed by `pactum-client`
cargo pactum ts [<idl.json> | -p <crate>] [--out contract.generated.d.ts]
cargo pactum ts [<idl.json> | -p <crate>] --client [--types-import ./types] [--runtime-import pactum-client] [--out contract.client.ts]

# OpenAPI 3.1.0 specification
cargo pactum openapi [<idl.json> | -p <crate>] [--routes <routes.json>] [--out openapi.json]
```

### `skill`: Install the embedded Agent Skill offline

```bash
cargo pactum skill [--dir <path>] [--global] [--claude]
```

## Declarative `pactum.toml`

Configure all workspace binding targets and optional purity check overrides once at the repository root:

```toml
[[target]]
lang = "python"
crate = "todos-contract"
features = ["server"]
out = "examples/todos/backend-python/generated"

[[target]]
lang = "wasm"
dir = "examples/todos/frontend-react"
release = true

[check]
# Optional overrides
crates = ["todos-contract", "kanban-logic"]
extra_banned_io_crates = ["surf"]
allow_io_crates = []
```
