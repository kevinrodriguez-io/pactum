---
title: CLI Reference (cargo pactum)
description: "Complete command reference for cargo-pactum: init, add, bindgen, skill, check, doctor, dev, idl, diff, schema, typescript/ts, openapi, pactum.toml, and purity rules."
section: Reference
order: 18
keywords:
  - cargo-pactum cli reference
  - cargo pactum check zero-io lint
  - cargo pactum diff --against main
  - cargo pactum bindgen --all pactum.toml
  - cargo pactum ts --client
  - cargo pactum openapi idl schema
---

Install once via `cargo binstall cargo-pactum` (prebuilt binaries) or `cargo install cargo-pactum` (from source). This installs both `cargo pactum <cmd>` and standalone `pactum <cmd>` with `--help` and `-V` on every subcommand.

## Commands

### `init`: Scaffold a workspace or add to an existing repo

```bash
cargo pactum init [name] [--with-logic] [--targets wasm,python,swift,kotlin,java,cs] [--no-skill]
```

- Creates `Cargo.toml`, `contract/`, optional `logic/` (`--with-logic`), `.agents/skills/pactum/` (unless `--no-skill`), and a ready-to-run `pactum.toml` whenever `--targets` is non-empty.
- Inside an existing Cargo `[workspace]` or `[package]`, adds `crates/<name>-contract` without touching existing crates.

### `add`: Scaffold contract items

```bash
cargo pactum add rule <name>
cargo pactum add model <Name> --fields "id:String,title:String"
cargo pactum add operation <name> --method POST --path "/api/items" --body CreateItemBody --response ItemView --status 201 [--params T] [--query T] [--headers T] [--errors 404,409]
cargo pactum add command <VariantName> --reply <ReplyType> [--fields "id:String"]
cargo pactum add logic <fn_name>
```

### `bindgen`: Build & generate polyglot BoltFFI bindings

```bash
# Single target
cargo pactum bindgen --lang <python|kotlin|swift|java|cs|wasm> [--features <csv>] [--out <dir>] [--lib-out <dir>] [--python <exe>] [--release]

# Every [[target]] declared in pactum.toml
cargo pactum bindgen --all [--only <csv>]
```

### `check`: Enforce zero-IO contract boundaries & skill spec

```bash
cargo pactum check [--dir <path>] [--skill <dir>] [-p <crate>]...
```

Expands globbed workspace members (honoring `exclude` and optional `pactum.toml` `[check]` overrides), inspects default and optional feature dependency trees for banned IO/DB/runtime crates, runs `syn` AST checks on `.rs` sources (catching aliased `std::{fs,net,process,env}`, `std::os::*`, `include*!` embeds, `build.rs`, `[lib] path`, `trait Controller`, `fn dispatch`, `fn/mod ws_channel`), and validates `.agents/skills/pactum/` frontmatter.

### `doctor`: Diagnose toolchain & workspace health

```bash
cargo pactum doctor [--dir <path>] [--config <pactum.toml>] [--json]
```

Checks Rust MSRV (`>= 1.90.0`), `pactum.toml` validity, discovered `*-contract` / `*-logic` crates, `Cargo.lock` `boltffi` version alignment (`=0.33.2`), `boltffi` CLI version, target-specific tools (`wasm32-unknown-unknown`, `wasm-opt`, `@boltffi/runtime` versions, Node.js `>= 18`), and `.agents/skills/pactum/` spec hygiene.

### `dev`: Watch contract crates & sync artifacts/bindings

```bash
cargo pactum dev [--dir <path>] [--config <pactum.toml>] [--artifacts-only] [--only <csv>] [--no-check] [--poll-ms 300] [--once]
```

Watches `src/**/*.rs`, `Cargo.toml`, and `pactum.toml` for changes, then runs `cargo pactum check`, regenerates configured `[[artifact]]` outputs, and (unless `--artifacts-only`) runs `cargo pactum bindgen --all`.

### `idl`: Extract `ContractCatalog` IDL JSON

```bash
cargo pactum idl [-p <crate>] [--features <csv>] [--out contract.idl.json] [--no-cache]
```

Extracts the full `ContractCatalog` JSON directly from a contract crate using a deterministic cached runner under `target/pactum-idl-runner/runners/` (pass `--no-cache` or `PACTUM_IDL_NO_CACHE=1` to bypass).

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

### `skill`: Install the embedded Agent Skills offline

```bash
cargo pactum skill [--dir <path>] [--global] [--claude] [--migration | --all]
```

Pass `--migration` to install the BoltFFI `0.33.2` upgrade skill (`pactum-migrate-boltffi`), or `--all` to install both `pactum` and `pactum-migrate-boltffi`.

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
crate = "todos-contract"
features = ["client"]
out = "examples/todos/frontend-react/src/generated"
release = true

[[artifact]]
kind = "typescript-client" # idl | json-schema | openapi | agent-tools | typescript | typescript-client
crate = "contacts-contract"
out = "frontend/src/api.generated.ts"
types-import = "./types"

[check]
# Optional overrides
crates = ["todos-contract", "kanban-logic"]
extra_banned_io_crates = ["surf"]
allow_io_crates = []
```

### Complete `pactum.toml` Schema

Keys accept both `snake_case` and `kebab-case` (e.g., `lib_out` / `lib-out`):

#### `[[target]]`

| Key | Type | Required | Description |
|---|---|---|---|
| `lang` | string | Yes | `python`, `kotlin`, `swift`, `java`, `cs`, or `wasm` (alias: `ts`, `typescript`, `node`, `nodejs`) |
| `crate` | string | No | Cargo package name (aliases: `crate_name`, `crate-name`) |
| `out` | path | No | Output directory for generated bindings |
| `lib_out` | path | No | Native library output dir (Kotlin `jniLibs` via `boltffi pack android`; C# `native/` copy) |
| `dir` | path | No | Working / project directory override |
| `config` | path | No | Path to `boltffi.toml` (or sibling overlay file) |
| `features` | string[] | No | Cargo features to enable (e.g., `["server"]` or `["client"]`) |
| `release` | bool | No | Build in release mode (default `false`) |
| `no_copy_lib` | bool | No | Generate binding sources only without copying/packing native libs |
| `python` | string | No | Python executable path for `boltffi pack python` |

#### `[[artifact]]`

| Key | Type | Required | Description |
|---|---|---|---|
| `kind` | string | Yes | `idl`, `json-schema`, `openapi`, `agent-tools`, `typescript` (`ts`), or `typescript-client` (`ts-client`) |
| `out` | path | Yes | Output file path |
| `crate` | string | No | Cargo package name (aliases: `crate_name`, `crate-name`) |
| `dir` | path | No | Workspace directory override |
| `features` | string[] | No | Cargo features for IDL extraction |
| `types_import` | string | No | Custom types import specifier for `typescript-client` |
| `runtime_import` | string | No | Override `pactum-client` import specifier |
| `routes` | path | No | Optional routes JSON path for `openapi` |

#### `[check]`

| Key | Type | Description |
|---|---|---|
| `crates` | string[] | Explicit package names to check (when non-empty and no `-p` flags are passed, **replaces** auto-discovery of `*-contract` / `*-logic`) |
| `extra_banned_io_crates` | string[] | Additional crate names forbidden in dependency trees |
| `allow_io_crates` | string[] | Audited crate names exempted from the default ban list |

### Default `cargo pactum check` Purity Rules

- **Banned crates** (checked across default + optional feature trees): `tokio`, `axum`, `hyper`, `hyper-util`, `reqwest`, `rusqlite`, `sqlx`, `mio`, `tonic`, `actix-web`, `warp`, `async-std`, `smol`, `diesel`, `sea-orm`, `postgres`, `tokio-postgres`, `redis`, `ureq`, `poem`, `rocket`, `salvo`, `tower-http`, `pactum-axum`.
- **Banned `std` modules (`syn` AST):** `std::fs`, `std::net`, `std::process`, `std::env`, and `std::os::{unix,windows,fd,wasi,linux,macos}` (catches aliased imports).
- **Banned macros & handler definitions (`syn` AST):** `include!`, `include_str!`, `include_bytes!`, `trait Controller`, `fn dispatch`, and `fn/mod ws_channel`.
- **Scanned source files:** In addition to `src/`, `build.rs` and custom `[lib] path` files (if present) are scanned with the same AST checker (their presence alone is allowed).

## GitHub Action (PR Contract Governance)

Run `cargo pactum check` and `cargo pactum diff --against` on pull requests with automatic PR summary comments using `.github/actions/pactum-check`:

```yaml
- uses: kevinrodriguez-io/pactum/.github/actions/pactum-check@main
  with:
    base-ref: main
    crate: contacts-contract
```
