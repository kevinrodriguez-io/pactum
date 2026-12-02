# Setup & Adoption (Greenfield & Existing Projects)

`pactum` adapts to both brand-new repositories and existing Rust or polyglot codebases.

## 1. Install tooling

```bash
# CLI for humans & CI (installs both `cargo-pactum` and `pactum` binaries)
cargo install cargo-pactum

# Agent skill (for Claude Code, Cursor, Codex, Antigravity, Gemini CLI)
npx skills add kevinrodriguez-io/pactum
# Or offline from the CLI:
cargo pactum skill
```

---

## 2. Greenfield or Existing Non-Rust Polyglot Repo

Use this when your repo currently has Python, Go, Node.js, ASP.NET Core, React/TS, Swift, or Kotlin apps with no `Cargo.toml` yet:

```bash
cargo pactum init my-app --with-logic --targets wasm
```

This creates:
- `Cargo.toml` — workspace root with `[profile.release]` and `[profile.wasm]` (`panic = "abort"`, `strip = true`).
- `logic/` (`my-app-logic`) — pure FFI-free crate depending only on `pactum` (for any shared business logic: calculations, state machines, permissions, derived state, parsers, and validation).
- `contract/` (`my-app-contract`) — `crate-type = ["cdylib", "staticlib", "rlib"]` with feature-gated `uniffi = "=0.31.2"`, `wasm32` runtime allocator (`uniffi-runtime-wasm = "=0.31.0-8"`), `pactum::setup_uniffi!()`, `src/logic.rs`, and `tests/roundtrip.rs`.
- `ubrn.config.yaml` (when `--targets wasm` is passed) — ready for `cargo pactum bindgen --lang wasm`.
- `.agents/skills/pactum/` — embedded agent skill so AI assistants in the repo automatically follow contract boundaries.

Pass `--targets node` as well if a Node.js server needs direct JS object NAPI bindings (`bindings-node/`).

Whenever `--targets` is non-empty (`python`, `swift`, `kotlin`, `go`, `cs`, `node`, `wasm`/`wasm2`), `init` also writes a ready-to-run `pactum.toml` with one `[[target]]` per requested target (existing `pactum.toml` files are never overwritten), so `cargo pactum bindgen --all` works immediately.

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

### Existing shared Rust core (`rust-domain`, UniFFI, NAPI-RS, `wasm-bindgen`)

If your repository already has a zero-IO shared Rust crate (such as a [`rust-domain`](https://github.com/kevinrodriguez-io/rust-domain) `core/` crate with UniFFI and optional NAPI-RS), you can either wrap `core/` alongside a new `*-contract` crate or adopt `pactum` in-place side-by-side with existing `#[uniffi::export]` types without breaking Xcode/Android Studio projects. See [existing-rust-cores.md](existing-rust-cores.md) for the detection checklist, UniFFI `0.32.1` vs `0.31.2` alignment, and eliminating NAPI mirror structs.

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
uniffi = ["dep:uniffi"]
server = [] # Optional scope feature for server-only async traits/checks
client = [] # Optional scope feature for client-only checks

[dependencies]
async-trait = "0.1" # Only required if exporting async foreign traits over uniffi =0.31.2
pactum = "0.7"
serde = { version = "1.0", features = ["derive"] }
uniffi = { version = "=0.31.2", optional = true }

[target.'cfg(target_arch = "wasm32")'.dependencies]
uniffi = { version = "=0.31.2", features = ["wasm-unstable-single-threaded"] }
uniffi-runtime-wasm = "=0.31.0-8"
```

> **Why feature-gate `uniffi`?** Keeping `uniffi` optional lets pure-Rust servers (`axum`, CLI tools) and `cargo test` compile fast without UniFFI FFI symbols, while `--features uniffi` (or `wasm32` builds) activates `setup_uniffi!()`, `*_host` codecs, `route_of`, and `#[pactum::export] pub fn` bindings.

---

## 5. Incremental Adoption in an Existing App

You do not have to migrate every endpoint at once:

1. **Pick one high-churn or drift-prone boundary first** (e.g., pricing/quote calculations, workflow state transitions, user signup, or a WebSocket frame enum).
2. **Define its `Model` + `define_rule!` + `@ METHOD "/path" = status` inside `contract/src/lib.rs`** and share any pure business logic (`#[export] pub fn` calculations, transition queries, eligibility checks, or `validate_*_draft` helpers) in `src/logic.rs` or `*-logic`.
3. **Wire the backend route** from `Endpoint` / `route_of(Endpoint.*)` and decode the request bytes through `decode_*` (or `decode_*_host`) while calling your shared `#[export]` business logic before/during your DB/service layer.
4. **Update the client** (Swift, Kotlin, React WASM2, or OpenAPI 3.1) to call the shared business logic directly, validate/encode via the generated bindings, or handle `422` `{ code, reason, issues }`.
5. **Enforce boundaries in CI** with `cargo test --workspace` and `cargo pactum check`.

---

## 6. Generating Bindings

```bash
# Built-in UniFFI 0.31.2 bindgen (use `--features server` / `--features client` to split scoped contracts):
cargo pactum bindgen --lang python --features server --out backend/generated
cargo pactum bindgen --lang kotlin --features client --out android/app/src/main/java
cargo pactum bindgen --lang swift  --features client --out ios/App/Generated

# Browser WASM2 (requires `uniffi-bindgen-react-native` / `ubrn` in frontend):
cargo pactum bindgen --lang wasm --dir frontend --release

# Node.js NAPI-RS addon:
cargo pactum bindgen --lang node --out backend/native --release

# Go & C# (requires pinned uniffi-bindgen-go / uniffi-bindgen-cs on PATH):
cargo pactum bindgen --lang go --out backend/internal
cargo pactum bindgen --lang cs --out backend/Generated [--lib-out backend/native] [--no-format]

# Run every `[[target]]` configured in `pactum.toml`:
cargo pactum bindgen --all [--only <csv>]
```
