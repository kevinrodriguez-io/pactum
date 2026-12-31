---
title: Troubleshooting & Common Pitfalls
description: Fast fixes for the most common serde, validation, BoltFFI, scoping, WASM, and cargo pactum check issues.
section: Reference
order: 19
keywords:
  - pactum troubleshooting
  - serde rename_all internally tagged enum
  - setup_boltffi scaffolding duplicate
  - boltffi version mismatch doctor
  - pactum check banned crate
---

Use this guide when something fails at compile time, bindgen time, or runtime. Start with `cargo pactum doctor` for toolchain and version checks.

## Serde & Validation Pitfalls

### Internally tagged enum fields stay `snake_case` instead of `camelCase`
**Symptom:** `FieldIssue.field` or JSON payloads contain `client_id` even though the enum has `#[serde(tag = "command", rename_all = "camelCase")]`.

**Why:** Serde applies enum-level `rename_all` to **variant names** only, not fields inside struct variants.

**Fix:** Add `#[serde(rename_all = "camelCase")]` to each struct variant with multi-word fields (or use enum-level `#[serde(rename_all_fields = "camelCase")]`):

```rust
#[derive(Serialize, Deserialize, Model)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum PeerCommand {
    #[serde(rename_all = "camelCase")]
    SendPing { client_id: String },
}
```

### Valid emails or dates fail with leading/trailing spaces
**Symptom:** `" ada@example.com "` returns `INVALID_EMAIL` or `INVALID_DATE`.

**Fix:** Validators intentionally do not trim implicitly. Pair them with `#[norm(trim)]` (or `norm(trim, lowercase)` in `define_rule!`).

### `#[constraint]` reports a `snake_case` field or misses UI highlight
**Fix:** Always set `field = "..."` in `#[constraint(..., field = "endAtMs")]` to the **wire key** (post-`serde` rename), not the Rust identifier.

### `timestamp_ms(after_now)` returns `TIMESTAMP_NO_CONTEXT`
**Fix:** Pass a `ValidationContext::with_now_ms(...)` via `validate_model_with` / `decode_with` instead of plain `validate_model` / `decode`.

## BoltFFI & Binding Pitfalls

### Duplicate `scaffolding!()` or `PactumBindError` errors
**Fix:** Call `#[cfg(feature = "boltffi")] pactum::setup_boltffi!();` **only**—never call `::boltffi::scaffolding!()` alongside it, because `setup_boltffi!()` invokes `scaffolding!()` internally.

### Primitive-only `#[export]` struct fails under `--features boltffi`
**Symptom:** Trait bound error referencing `Copy` on a struct containing only primitives (`bool`, integers, floats).

**Fix:** BoltFFI promotes primitive-only records to zero-copy direct structs. Derive `Copy` on them (`#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Model)]`).

### Multiple traits (`resolver = A + B`) rejected on `#[export(scope(...))]`
**Fix:** BoltFFI bridges one callback trait per `*_async_host` wrapper. For non-Rust hosts, either declare one `#[export] pub trait` containing all methods directly (supertrait methods are not forwarded over BoltFFI), or take separate `&dyn Trait` parameters on an `#[export] pub async fn`. `resolver = A + B` works on pure-Rust `#[pactum(scope(...))]` (e.g., with `pactum-axum`).

### Python callback traits hang or fail with `TypeError`
**Fix:** In BoltFFI `0.33.2`, exported `async fn` calls are `await`-able in `asyncio`, but Python callback trait methods are **synchronous** and return a `(ok, value_or_error)` tuple:

```python
class SqliteUserStore:
    def email_available(self, email: str) -> tuple[bool, bool | contract.PactumBindError]:
        row = DB.execute("SELECT 1 FROM users WHERE email = ? LIMIT 1", (email,)).fetchone()
        return (True, row is None)
```

### Android `UnsatisfiedLinkError` after running `cargo ndk`
**Fix:** Bare `cargo ndk build` does not compile BoltFFI's generated `jni/jni_glue.c`. Run `cargo pactum bindgen --lang kotlin --out <java-dir> --lib-out <jniLibs-dir>` (which invokes `boltffi pack android`).

### `boltffi` or `@boltffi/runtime` version skew
**Fix:** Keep exact pins across all layers: `boltffi = "=0.33.2"` in `Cargo.toml`, `boltffi_cli` `0.33.2`, and `"@boltffi/runtime": "0.33.2"` in every JS/TS `package.json`. Run `cargo pactum doctor` to diagnose mismatches in one command.

## `cargo pactum check` Pitfalls

### `check` flags an allowed crate or utility
- Verify you didn't accidentally add a host crate (`axum`, `pactum-axum`, `tokio`, `reqwest`, `rusqlite`, `sqlx`, etc.) to `*-contract` or `*-logic` (even under optional features!).
- For intentional, audited exceptions in a custom workspace crate, configure `[check]` in `pactum.toml` (`allow_io_crates = [...]`).

### `check` skips a non-standard crate name (e.g., `core/`)
**Fix:** Pass `-p core` (`cargo pactum check -p core`) or list `crates = ["core", "my-app-contract"]` under `[check]` in `pactum.toml`. Note that when `[check].crates` is non-empty (and no `-p` flags are passed), it **replaces** auto-discovery of `*-contract` / `*-logic` crates, so include every crate you want checked.

## WASM & `pactum-client` Pitfalls

### Browser `fetch` / `decode*Host` type mismatch in TypeScript
- Pass `new Uint8Array(await res.arrayBuffer())` to `decode*Host` (not raw `ArrayBuffer`).
- Pass `null` (not `undefined`) for `Option<T>` parameters.
- BoltFFI's `encode*Host` already returns an owned `Uint8Array<ArrayBuffer>`—pass `bytes as Uint8Array<ArrayBuffer>` directly to `fetch` without `.slice()`.

### Client bundle includes server-only resolver traits
**Fix:** Gate server scopes and traits with `feature = "server"`, then run `cargo pactum bindgen --lang wasm --features client --release` (and `--features server` for the backend build).

### `pactum-axum` rejects valid JSON with `415 Unsupported Media Type`
**Fix:** Ensure requests send a single `Content-Type: application/json` (or `application/msgpack`) header. Missing, duplicate, or `text/plain` headers are intentionally rejected with `415`.
