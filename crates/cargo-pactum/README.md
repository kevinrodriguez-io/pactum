# `cargo-pactum`

CLI (`cargo pactum` / `pactum`) for scaffolding, checking, diffing, documenting, and generating polyglot BoltFFI bindings for [`pactum`](https://crates.io/crates/pactum) contracts.

## Install

```bash
cargo binstall cargo-pactum   # prebuilt binary
# or:
cargo install cargo-pactum
```

## Commands

| Command | Purpose |
|---|---|
| `init` | Scaffold a zero-IO contract workspace, optional `*-logic` crate, `pactum.toml`, and Agent Skill |
| `add` | Scaffold a `rule`, `model`, `operation`, `command`, or pure `logic` function |
| `bindgen` | Build & generate BoltFFI bindings (`python`, `kotlin`, `swift`, `java`, `cs`, `wasm`) or `--all` from `pactum.toml` |
| `check` | Enforce zero-IO contract boundaries across dependency trees & `syn` AST + validate skill metadata |
| `doctor` | Diagnose Rust MSRV (`1.90+`), `boltffi` `0.33.2`, `wasm32`, `@boltffi/runtime`, and `pactum.toml` health |
| `dev` | Watch contract/logic crates and incrementally re-run `check`, `[[artifact]]`, and `[[target]]` bindgens |
| `idl` | Extract `ContractCatalog` IDL JSON directly from a contract crate |
| `diff` | Detect breaking vs non-breaking changes (`<old> <new>` or `--against <git-ref>`) |
| `schema` | Render JSON Schema, Agent Tools, TypeScript `.d.ts`, or `pactum-client` |
| `typescript` (`ts`) | Emit TypeScript declarations or a thin typed HTTP/WS client (`--client`) |
| `openapi` | Render OpenAPI 3.1 JSON |
| `skill` | Install embedded `pactum` / `pactum-migrate-boltffi` Agent Skills offline |

Full CLI & `pactum.toml` reference: <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/cli.md>.

## License

Apache-2.0
