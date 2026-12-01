# Changelog

All notable changes to `pactum` are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- **Richer HTTP operations in `contract!`:** Optional `params <Type>`, `query <Type>`, `headers <Type>`, and `errors [404, 409, ...]` clauses on operations, propagated into `OperationSpec`, `contract_catalog().models`, OpenAPI 3.1 (`parameters`, `422` + declared error responses), Agent Tools schemas, TypeScript `ContractOperations`, and `cargo pactum diff`.
- **`cargo pactum idl` & live crate rendering:** New `cargo pactum idl [-p <crate>] [--features <csv>] [--out <file>]` extracts `ContractCatalog` JSON directly from any contract crate; `schema`, `typescript`/`ts`, and `openapi` accept `-p`/`--dir` directly without requiring a pre-saved `<idl.json>` file.
- **`cargo pactum diff --against <git-ref>`:** Diffs tracked `<idl.json>` against `git show <ref>:<path>` or extracts and compares live catalogs via temporary detached worktree.
- **Declarative `pactum.toml`:** `[[target]]` configuration drives `cargo pactum bindgen --all [--only <csv>]`, supports `--lib-out` and `--no-format`, parses custom `ts:` paths from `ubrn.config.yaml` for `wasm-opt`, and supports `[check]` allow/ban overrides (`allow_io_crates`, `extra_banned_io_crates`, `crates`).
- **CI, docs & diagnostics:** Added `.github/workflows/ci.yml` (Clippy, workspace/feature-isolation/doctest suites, MSRV `1.90.0`, WASM release size budget, packaging dry-run), property tests (`proptest`), proc-macro diagnostic tests, `scaffold_compiles` integration test, runnable rustdoc examples, `CONTRIBUTING.md`, and `SECURITY.md`.

### Changed
- **Workspace hygiene:** Unified crate versions and lints via `[workspace.package]` / `[workspace.lints]`; decoupled `uniffi-bindgen` into a standalone excluded workspace.
- **Macro internals & CLI tooling:** Modularized `pactum-syntax::model` and `pactum-macros::export` with shared `pactum_syntax::scope`; migrated `cargo-pactum` to `clap` (derive), `toml_edit`, `glob` workspace discovery (honoring `exclude`), and AST-based `syn::visit::Visit` purity checks.

### Deprecated
- Marked `ServerEnvelope::from_wire_error` as `#[deprecated(since = "0.4.0")]` in favor of `ServerEnvelope::from_pactum_error`.

### Fixed
- Eliminated non-ASCII UTF-8 slicing panic and signed-number `+` acceptance in `check_rfc3339` / `check_ymd`.
- Rejected multi-`@` / whitespace / bad label edge cases in `check_email` and integer precision loss / `NaN` bypasses across numeric/NAPI bounds.
- Bounded `peek_string_field` via `DEFAULT_PEEK_MAX_BYTES` (`peek_string_field_bounded`) and fixed `json` / `msgpack` feature isolation so `msgpack`-only builds never pull `serde_json`.

## [0.4.0] - Initial crates.io release

- Initial workspace release of `pactum`, `pactum-core`, `pactum-annotations`, `pactum-annotations-macros`, `pactum-macros`, `pactum-syntax`, and `cargo-pactum`.
