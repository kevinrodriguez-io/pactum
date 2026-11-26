# Pinned versions

Verified **2026-11-25**. Prefer exact `=` pins for contract and binding crates.

| Component | Pin | Notes |
|---|---|---|
| Rust MSRV | `1.90` | Floor for this workspace |
| `uniffi` | `=0.31.2` | Shared by Swift, Kotlin, Python, Go, and wasm2 |
| `uniffi-bindgen-go` | `v0.7.1+v0.31.0` | NordSecurity, built in `uniffi-bindgen` |
| `uniffi-bindgen-react-native` | `0.31.0-8` | npm CLI `ubrn`; wasm2 flavor |
| `@ubjs/core` / `@ubjs/wasm` | `0.31.0-8` | Browser player |
| `uniffi-runtime-wasm` | `=0.31.0-8` | wasm32 allocator, via `setup_uniffi!` |
| `napi` / `napi-derive` | `=3.16.3` / `=3.7.2` | Node addon |
| `serde` | `=1.0.229` | |
| `serde_json` | `=1.0.154` | |
| `rmp-serde` | `=1.3.1` | MessagePack named maps |
| `thiserror` | `=2.0.21` | |
| `syn` | `=3.0.10` | Proc-macros |
| `quote` | `=1.0.47` | |
| `proc-macro2` | `=1.0.107` | |
| `heck` | `=0.5.0` | camelCase / snake_case for catalogs |

Host tooling (Xcode, Android Studio, Node) stays on whatever the user already runs when generating UniFFI bindings for a product app.
