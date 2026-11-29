# Pinned versions

Verified **2026-11-28**. Keep exact `=` pins on FFI/bindgen crates so scaffolding and generated bindings never skew; pure-Rust ecosystem crates use standard SemVer ranges locked by `Cargo.lock`.

| Component | Pin | Policy | Notes |
|---|---|---|---|
| Rust MSRV | `1.90` | Floor | Workspace minimum |
| `uniffi` | `=0.31.2` | Exact `=` | Shared by Swift, Kotlin, Python, Go, C#, and wasm2 |
| `uniffi-bindgen-go` | `v0.7.1+v0.31.0` | Exact tag | NordSecurity Go generator |
| `uniffi-bindgen-cs` | `v0.11.1+v0.31.0` | Exact tag | NordSecurity C# generator |
| `uniffi-bindgen-react-native` | `0.31.0-8` | Exact | npm CLI `ubrn`; wasm2 flavor |
| `@ubjs/core` / `@ubjs/wasm` | `0.31.0-8` | SemVer/lock | Browser player |
| `uniffi-runtime-wasm` | `=0.31.0-8` | Exact `=` | wasm32 allocator, via `pactum::setup_uniffi!` |
| `napi` / `napi-derive` / `napi-build` | `=3.16.3` / `=3.7.2` / `=2.7.0` | Exact `=` | Node addon (`"async"` feature needed on `napi` for async resolver traits/fns) |
| `async-trait` | `"0.1"` | SemVer + lock | Required for `#[pactum::async_trait]` and UniFFI `=0.31.2` async foreign traits |
| `serde` / `serde_json` | `"1.0"` | SemVer + lock | |
| `rmp-serde` | `"1.3"` | SemVer + lock | MessagePack named maps |
| `thiserror` | `"2.0"` | SemVer + lock | |
| `syn` / `quote` / `proc-macro2` | `"3.0"` / `"1.0"` / `"1.0"` | SemVer + lock | Proc-macros |
| `heck` | `"0.5"` | SemVer + lock | Serde/catalog case conversion |

Host tooling (Xcode, Android Studio, Node, Go, Python, .NET) stays on the user's installed version.
