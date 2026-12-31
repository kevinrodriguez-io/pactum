# Contributing to `pactum`

Thank you for helping improve `pactum`!

## Development Prerequisites

- **Rust `1.90+`** (`rustup toolchain install 1.90.0` or newer stable toolchain) with `clippy` and `wasm32-unknown-unknown` target when working on BoltFFI WASM.
- Optional bindgen tooling for cross-language examples: see [Quick Start & Setup (Prerequisites by Target)](https://pactum.kevinrodriguez.io/docs/getting-started#prerequisites-by-target).

## Repository Boundaries

Please read [AGENTS.md](AGENTS.md) before modifying crates or skills:

1. **Zero-IO contracts and logic:** `*-contract` and `*-logic` crates must remain strictly free of HTTP routers, databases, async runtimes, `std::{fs,net,process,env}`, `trait Controller`, `fn dispatch`, and `fn/mod ws_channel` definitions. Enforce this with `cargo run -p cargo-pactum -- check`.
2. **Feature isolation:** `pactum` and `pactum-core` support `--no-default-features`, `--features json`, and `--features msgpack`. Never let `msgpack`-only builds pull `serde_json` or `json`-only builds pull `rmp-serde`.
3. **Canonical Agent Skill sync:** Edit agent skill files in `.agents/skills/pactum/` first, then copy identically into `crates/cargo-pactum/embedded-skill/` (never edit through `.claude/skills`).

## Verification Before Opening a PR

Run these checks locally before submitting changes:

```bash
cargo test --workspace
cargo test --doc --workspace
cargo test -p todos-contract --features boltffi,server,client
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p cargo-pactum -- check
RUSTDOCFLAGS="-D warnings" cargo doc -p pactum -p pactum-core -p pactum-annotations -p pactum-syntax -p pactum-macros -p pactum-annotations-macros -p pactum-axum --no-deps
bash scripts/publish.sh --dry-run --offline
```
