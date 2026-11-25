# Pinned versions

Verified **2026-11-25**. Prefer exact `=` pins for contract and binding crates.

| Component | Pin | Notes |
|---|---|---|
| Rust MSRV | `1.90` | UniFFI 0.32.x floor |
| `uniffi` | `=0.32.1` | In-workspace bindgen must match |
| `serde` | `=1.0.229` | |
| `serde_json` | `=1.0.154` | |
| `rmp-serde` | `=1.3.1` | MessagePack named maps |
| `thiserror` | `=2.0.21` | |
| `syn` | `=3.0.10` | Proc-macros |
| `quote` | `=1.0.47` | |
| `proc-macro2` | `=1.0.107` | |
| `heck` | `=0.5.0` | camelCase / snake_case for catalogs |

Host tooling (Xcode, Android Studio, Node) stays on whatever the user already runs when generating UniFFI bindings for a product app.
