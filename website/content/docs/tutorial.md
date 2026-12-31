---
title: 10-Minute End-to-End Tutorial
description: Build a zero-IO notes contract from scratch with a rule, pure business logic, Axum host, TypeScript client, tests, and breaking-change diff.
section: Start
order: 4
keywords:
  - pactum tutorial
  - rust api contract walkthrough
  - rust axum typescript tutorial
  - cargo pactum init add diff tutorial
---

This walkthrough takes a brand-new repository from `cargo pactum init` to a tested zero-IO contract crate, a typed Rust Axum endpoint, a generated TypeScript client, and a CI-ready breaking-change diff.

## 1. Scaffold the Workspace

```bash
cargo binstall cargo-pactum
cargo pactum init notes-app --dir notes-app --with-logic
cd notes-app
```

This generates:

```text
notes-app/
├── Cargo.toml
├── .agents/skills/pactum/
├── logic/       # notes-app-logic (pure FFI-free domain policies)
└── contract/    # notes-app-contract (wire models, codecs, Endpoint, exports)
    └── tests/roundtrip.rs
```

## 2. Add a Rule, Models, Pure Logic, and an Operation

Scaffold the boilerplate with `cargo pactum add` (or write it directly in `contract/src/lib.rs` and `logic/src/lib.rs`):

```rust
// contract/src/lib.rs
use pactum::{contract, define_rule, export, validate_model, Error, Model};
use serde::{Deserialize, Serialize};

#[cfg(feature = "boltffi")]
pactum::setup_boltffi!();

define_rule! {
    pub rule slug_tag: String => [
        norm(trim, lowercase),
        check(slug, string(min = 1, max = 24)),
    ];
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateNoteBody {
    /// Human-readable note title.
    #[norm(trim)]
    #[check(string(min = 1, max = 120))]
    pub title: String,
    #[check(list(max = 5, unique), each(rule = slug_tag))]
    pub tags: Vec<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct NoteView {
    pub id: i64,
    pub title: String,
    pub tags: Vec<String>,
}

/// Pure business logic: estimates reading time in minutes (at least 1).
#[export]
pub fn estimate_read_minutes(word_count: u32) -> u32 {
    word_count.div_ceil(200).max(1)
}

/// Live in-memory draft validation (zero JSON/MessagePack overhead).
#[export]
pub fn validate_note_draft(title: &str, tags: Vec<String>) -> Result<CreateNoteBody, Error> {
    validate_model(CreateNoteBody {
        title: title.to_string(),
        tags,
    })
}

contract! {
    name: "notes",
    operations: [
        /// Create a new note.
        create_note(CreateNoteBody) -> NoteView @ POST "/api/notes" = 201,
    ],
    models: [CreateNoteBody, NoteView],
}
```

## 3. Write an Offline Contract Test

In `contract/tests/roundtrip.rs`, verify both wire formats and camelCase `FieldIssue` keys with zero database or network setup:

```rust
use notes_app_contract::{
    decode_create_note_body, encode_create_note_body, estimate_read_minutes, CreateNoteBody,
};
use pactum::Format;

#[test]
fn note_roundtrips_and_normalizes_tags() {
    for format in [Format::Json, Format::Binary] {
        let bytes = encode_create_note_body(
            CreateNoteBody {
                title: "  Hello Pactum  ".into(),
                tags: vec![" Rust ".into(), "apis".into()],
            },
            format,
        )
        .unwrap();
        let decoded = decode_create_note_body(&bytes, format).unwrap();
        assert_eq!(decoded.title, "Hello Pactum");
        assert_eq!(decoded.tags, vec!["rust", "apis"]);
    }
    assert_eq!(estimate_read_minutes(250), 2);
}

#[test]
fn duplicate_tags_report_wire_key() {
    let err = encode_create_note_body(
        CreateNoteBody {
            title: "Hello".into(),
            tags: vec!["rust".into(), "RUST".into()],
        },
        Format::Json,
    )
    .unwrap_err();
    assert!(err.issues().iter().any(|i| i.field == "tags" && i.code == "LIST_NOT_UNIQUE"));
}
```

Run tests and enforce the zero-IO contract boundary:

```bash
cargo test --workspace && cargo pactum check
```

## 4. Bind the Route in a Host (`pactum-axum`)

In a separate host crate (never inside `notes-app-contract` or `notes-app-logic`), depend on `pactum-axum` and `notes-app-contract`:

```rust
use axum::Router;
use notes_app_contract::{contract_openapi_json, ops, NoteView};
use pactum_axum::{OpInput, PactumError, PactumRouterExt};

async fn create_note(
    OpInput { body, .. }: OpInput<ops::CreateNote>,
) -> Result<NoteView, PactumError> {
    Ok(NoteView {
        id: 1,
        title: body.title,
        tags: body.tags,
    })
}

pub fn app() -> Router {
    Router::new()
        .pactum_route::<ops::CreateNote, _, _>(create_note)
        .pactum_openapi("/openapi.json", contract_openapi_json)
}
```

Method (`POST`), path (`/api/notes`), body type (`CreateNoteBody`), response type (`NoteView`), and status (`201`) are all checked at compile time.

## 5. Generate a Client & Specs

Choose zero-WASM TypeScript (`pactum-client`), OpenAPI 3.1, or BoltFFI bindings for any of the 7 foreign runtimes:

```bash
# Zero-WASM typed TypeScript client
cargo pactum ts -p notes-app-contract --client --out frontend/src/api.generated.ts

# OpenAPI 3.1 spec
cargo pactum openapi -p notes-app-contract --out openapi.json

# Snapshot baseline IDL for breaking-change detection
cargo pactum idl -p notes-app-contract --out contract.idl.json
```

If you later install `boltffi_cli` `0.33.2`, generate shared WASM, Swift, Kotlin, Java, Python, or C# bindings from the exact same crate:

```bash
cargo pactum bindgen --lang wasm -p notes-app-contract --out frontend/src/generated --release
```

## 6. Evolve Safely With `cargo pactum diff`

Add an optional field with `#[serde(default)]` (`pub pinned: Option<bool>`), then compare against your saved IDL or git branch:

```bash
cargo pactum diff --against main -p notes-app-contract
```

Non-breaking changes exit `0`; removed fields, newly required fields, tightened bounds, or status changes exit `1` with a structured diff report.

## Next Steps

- [Models, Rules & Validation](/docs/annotations) for the full `#[norm]`, `#[check]`, and `#[constraint]` catalog.
- [Scoped & Async Validation](/docs/scopes-and-async) for host-resolved DB uniqueness checks.
- [Testing in Rust](/docs/testing) for deterministic clocks, mock async resolvers, and schema snapshot tests.
- [Client Tracks](/docs/clients) for BoltFFI vs `pactum-client` vs OpenAPI 3.1.
