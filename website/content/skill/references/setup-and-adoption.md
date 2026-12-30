# Setup & Adoption (Greenfield & Existing Projects)

`pactum` adapts to both brand-new repositories and existing Rust or polyglot codebases.

## 1. Install tooling

```bash
# CLI for humans & CI (installs both `cargo-pactum` and `pactum` binaries)
cargo install cargo-pactum

# BoltFFI bindgen & pack CLI (pinned to match `boltffi = "=0.33.2"`)
cargo install boltffi_cli --version 0.33.2
# (or download the prebuilt binary from https://github.com/boltffi/boltffi/releases/tag/v0.33.2)

# Agent skill (for Claude Code, Cursor, Codex, Antigravity, Gemini CLI)
npx skills add kevinrodriguez-io/pactum
# Or offline from the CLI:
cargo pactum skill
```

---

## 2. Greenfield or Existing Non-Rust Polyglot Repo

Use this when your repo currently has Python, Node.js, ASP.NET Core, Java, React/TS, Swift, or Kotlin apps with no `Cargo.toml` yet:

```bash
cargo pactum init my-app --with-logic --targets wasm
```

This creates:
- `Cargo.toml`: workspace root with `[profile.release]` and `[profile.wasm]` (`panic = "abort"`, `strip = true`).
- `logic/` (`my-app-logic`): pure FFI-free crate depending only on `pactum` (for any shared business logic: calculations, state machines, permissions, derived state, parsers, and validation).
- `contract/` (`my-app-contract`): `crate-type = ["cdylib", "staticlib", "rlib"]` with feature-gated `boltffi = "=0.33.2"`, `pactum::setup_boltffi!()`, `src/logic.rs`, and `tests/roundtrip.rs`.
- `pactum.toml` (when `--targets` is non-empty: `python`, `swift`, `kotlin`, `java`, `cs`, `wasm` / `node`): one `[[target]]` per requested target (existing `pactum.toml` files are never overwritten), so `cargo pactum bindgen --all` works immediately.
- `.agents/skills/pactum/`: embedded agent skill so AI assistants in the repo automatically follow contract boundaries.

One BoltFFI WASM/TypeScript package (`--targets wasm`) ships `bundler.js`, `web.js`, and `node.js` entrypoints, serving both browser frontends and Node.js servers with no separate native Node addon crate.

---

## 3. Adding `pactum` to an Existing Rust Project

### Existing Cargo `[workspace]`

Run inside the workspace root:

```bash
cargo pactum init billing --with-logic
```

`cargo pactum init` leaves every existing crate untouched, creates `crates/billing-contract` (and `crates/billing-logic` when `--with-logic` is passed), and appends only the new member paths to `[workspace].members`.

### Existing single-package Rust crate (`[package]`)

Run inside the crate root:

```bash
cargo pactum init my-app
```

`cargo pactum init` creates `crates/my-app-contract` and appends a `[workspace]` table to the root `Cargo.toml`. To use the contract inside your existing Rust server/app, add to root `[dependencies]`:

```toml
my-app-contract = { path = "crates/my-app-contract" }
```

Your existing binary/server keeps its HTTP router, database, and async runtime (`axum`, `tokio`, `sqlx`), while `my-app-contract` stays pure and IO-free.

### Existing shared Rust core (`rust-domain`, custom FFI, `wasm-bindgen`)

If your repository already has a zero-IO shared Rust crate (such as a [`rust-domain`](https://github.com/kevinrodriguez-io/rust-domain) `core/` crate), you can either wrap `core/` alongside a new `*-contract` crate or adopt `pactum` in-place side-by-side without breaking Xcode/Android Studio projects. See [existing-rust-cores.md](existing-rust-cores.md) for the detection checklist and incremental adoption steps.

---

## 4. Anatomy of a `*-contract/Cargo.toml`

```toml
[package]
name = "orders-contract"
version = "0.1.0"
edition = "2021"
rust-version = "1.90"

[lib]
crate-type = ["cdylib", "staticlib", "rlib"]

[features]
default = []
boltffi = ["dep:boltffi"]
server = [] # Optional scope feature for server-only async traits/checks
client = [] # Optional scope feature for client-only checks

[dependencies]
async-trait = "0.1" # Only required if exporting async callback traits
boltffi = { version = "=0.33.2", optional = true }
pactum = "0.7"
serde = { version = "1.0", features = ["derive"] }
```

> **Why feature-gate `boltffi`?** Keeping `boltffi` optional lets pure-Rust servers (`axum`, CLI tools) and `cargo test` compile fast without FFI symbols, while `--features boltffi` activates `setup_boltffi!()`, `*_host` codecs, `route_of`, and `#[pactum::export] pub fn` bindings.

---

## 5. Incremental Adoption in an Existing App

You do not have to migrate every endpoint at once:

1. **Pick one high-churn or drift-prone boundary first** (e.g., pricing/quote calculations, workflow state transitions, user signup, or a WebSocket frame enum).
2. **Define its `Model` + `define_rule!` + `@ METHOD "/path" = status` inside `contract/src/lib.rs`** and share any pure business logic (`#[export] pub fn` calculations, transition queries, eligibility checks, or `validate_*_draft` helpers) in `src/logic.rs` or `*-logic`.
3. **Wire the backend route** from `Endpoint` / `route_of(Endpoint.*)` and decode the request bytes through `decode_*` (or `decode_*_host`) while calling your shared `#[export]` business logic before/during your DB/service layer.
4. **Update the client** (Swift, Kotlin, Java, React/Node WASM, or OpenAPI 3.1) to call the shared business logic directly, validate/encode via the generated bindings, or handle `422` `{ code, reason, issues }`.
5. **Enforce boundaries in CI** with `cargo test --workspace` and `cargo pactum check`.

---

## 6. Generating Bindings

```bash
# BoltFFI bindgen (use `--features server` / `--features client` to split scoped contracts):
cargo pactum bindgen --lang python --features server --out backend/generated [--python .venv/bin/python]
cargo pactum bindgen --lang kotlin --features client --out android/app/src/main/java
cargo pactum bindgen --lang swift  --features client --out ios/App/Generated
cargo pactum bindgen --lang java   --features server --out backend/java/generated
cargo pactum bindgen --lang cs     --features server --out backend/Generated [--lib-out backend/native]

# Browser & Node.js WASM/TypeScript package (requires wasm32-unknown-unknown + @boltffi/runtime@0.33.2 + typescript + @types/node):
cargo pactum bindgen --lang wasm --features client --out frontend/src/generated --release
cargo pactum bindgen --lang wasm --features server --out backend-node/generated --release

# Run every `[[target]]` configured in `pactum.toml`:
cargo pactum bindgen --all [--only <csv>]
```
