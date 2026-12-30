# Pinned versions

Verified **2026-12-29**. Keep exact `=` pins on BoltFFI crates/CLI/runtime so scaffolding and generated bindings never skew; pure-Rust ecosystem crates use standard SemVer ranges locked by `Cargo.lock`.

| Component | Pin | Policy | Notes |
|---|---|---|---|
| Rust MSRV | `1.90` | Floor | Workspace minimum |
| `pactum` / `cargo-pactum` | `"0.7"` (`0.7.0`) | SemVer + lock | Contract & CLI crates (`pactum::setup_boltffi!` needs zero `thiserror`) |
| `boltffi` | `=0.33.2` | Exact `=` | Shared across Swift, Kotlin, Java, C#, Python, Browser WASM, and Node.js WASM |
| `boltffi_cli` (`boltffi`) | `0.33.2` | Exact | Single bindgen & pack CLI for all BoltFFI targets |
| `@boltffi/runtime` | `0.33.2` | Exact | npm runtime used by both Browser and Node.js WASM packages (`package.json` also needs `typescript` + `@types/node` for `boltffi pack wasm`) |
| `async-trait` | `"0.1"` | SemVer + lock | Only needed in contract `Cargo.toml` when exporting `#[pactum::export] trait` async callback interfaces |
| `serde` / `serde_json` | `"1.0"` | SemVer + lock | |
| `rmp-serde` | `"1.3"` | SemVer + lock | MessagePack named maps |
| `thiserror` | `"2.0"` | SemVer + lock | Internal to `pactum-core` (not required in user contract crates) |
| `syn` / `quote` / `proc-macro2` | `"3.0"` / `"1.0"` / `"1.0"` | SemVer + lock | Proc-macros |
| `heck` | `"0.5"` | SemVer + lock | CLI / export identifier case conversion |

Host tooling (Xcode, Android Studio, Node 18+, Python 3.10+, JDK, .NET 8+, optional `wasm-opt`) stays on the user's installed version.
