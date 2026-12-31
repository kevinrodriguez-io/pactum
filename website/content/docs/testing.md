---
title: Testing in Rust
description: "Test wire round-trips (JSON & MessagePack), normalization, FieldIssue wire keys, pure business logic, scoped async resolvers, routes, and schema snapshots offline with cargo test."
section: Core Concepts
order: 11
keywords:
  - rust contract testing
  - cargo test without database or tokio
  - pactum roundtrip test
  - test messagepack json codecs rust
  - test fieldissue wire keys
  - mock async resolver trait rust
  - validationcontext deterministic time test
  - snapshot test typescript openapi rust
---

One of the largest practical payoffs of `pactum`'s zero-IO boundary is fast, deterministic testing. Because `*-contract` and `*-logic` crates feature-gate `boltffi` (`default = []`) and ban HTTP servers, databases, and async runtimes, `cargo test` compiles quickly and tests the exact validation rules, codecs, routes, and business logic that ship to Rust, Browser & Node.js WASM, Swift, Kotlin, Java, Python, and C#, with zero simulators, Docker containers, or network calls.

## 1. Wire Round-Trip Tests (`Format::Json` & `Format::Binary`)

Place integration tests in `contract/tests/roundtrip.rs` (`cargo pactum init` scaffolds this file automatically). Test both `Format::Json` and `Format::Binary` (MessagePack) to verify normalization and wire parity:

```rust
use bookings_contract::{
    decode_create_booking_body, encode_create_booking_body, CreateBookingBody,
};
use pactum::Format;

#[test]
fn booking_normalizes_and_roundtrips_json_and_msgpack() {
    for format in [Format::Json, Format::Binary] {
        let bytes = encode_create_booking_body(
            CreateBookingBody {
                host_handle: "  Alice_Dev  ".into(),
                guest_name: "  Ada Lovelace ".into(),
                reach_at: " ada@example.com ".into(),
                tags: vec![" Rust ".into(), "systems".into()],
                start_at_ms: 1_765_000_000_000,
                end_at_ms: 1_765_003_600_000,
            },
            format,
        )
        .unwrap();

        let decoded = decode_create_booking_body(&bytes, format).unwrap();
        assert_eq!(decoded.host_handle, "alice_dev");
        assert_eq!(decoded.guest_name, "Ada Lovelace");
        assert_eq!(decoded.reach_at, "ada@example.com");
        assert_eq!(decoded.tags, vec!["rust", "systems"]);
    }
}
```

## 2. Asserting `FieldIssue` Wire Keys & Constraints

Assert both `err.code()` and the exact wire keys in `err.issues()` so you guarantee camelCase `serde` field names and cross-field `#[constraint]` rules behave identically on every platform:

```rust
#[test]
fn invalid_window_and_contact_report_wire_keys() {
    let err = encode_create_booking_body(
        CreateBookingBody {
            host_handle: "alice_dev".into(),
            guest_name: "Ada".into(),
            reach_at: "not-email-or-phone".into(),
            tags: vec![],
            start_at_ms: 1_765_003_600_000,
            end_at_ms: 1_765_000_000_000,
        },
        Format::Json,
    )
    .unwrap_err();

    assert!(err
        .issues()
        .iter()
        .any(|i| i.field == "reachAt" && i.code == "ANY_FAILED"));
    assert!(err
        .issues()
        .iter()
        .any(|i| i.field == "endAtMs" && i.code == "INVALID_WINDOW"));
}
```

## 3. Deterministic Time Validation (`ValidationContext`)

Never rely on wall-clock time in unit tests. Pass a fixed `ValidationContext::with_now_ms(...)` into `pactum::validate_model_with` or `pactum::decode_with` to test `timestamp_ms(after_now)` and `before_now` deterministically:

```rust
use pactum::{validate_model_with, ValidationContext};

#[test]
fn timestamp_checks_use_deterministic_clock() {
    let ctx = ValidationContext::with_now_ms(1_765_000_000_000);

    let future = ScheduledJob {
        run_at_ms: 1_765_000_060_000,
    };
    assert!(validate_model_with(future, &ctx).is_ok());

    let past = ScheduledJob {
        run_at_ms: 1_764_999_999_000,
    };
    let err = validate_model_with(past, &ctx).unwrap_err();
    assert_eq!(err.code(), "TIMESTAMP_NOT_AFTER_NOW");
}
```

## 4. Testing Shared Business Logic Directly

Pure `#[export] pub fn` functions (calculations, state machines, permission checks, parsers, and live draft validators) are ordinary Rust functions. Test them directly with zero serialization or mocks:

```rust
use kanban_contract::{
    allowed_next_columns, validate_card_draft, validate_card_move, wip_remaining,
};

#[test]
fn exported_kanban_logic_enforces_workflow_and_wip_rules() {
    assert_eq!(wip_remaining(1), 2);

    let draft =
        validate_card_draft("  Ship docs ", " DOING ", Some(" Ada ".into()), 2).unwrap();
    assert_eq!(draft.title, "Ship docs");
    assert_eq!(draft.column, "doing");
    assert_eq!(draft.assignee.as_deref(), Some("ada"));

    let no_assignee = validate_card_draft("Task", "doing", None, 0).unwrap_err();
    assert_eq!(no_assignee.code(), "ASSIGNEE_REQUIRED");

    let skip = validate_card_move("todo", "done", Some("ada".into()), 0).unwrap_err();
    assert_eq!(skip.code(), "SKIP_DOING");

    assert_eq!(
        allowed_next_columns("todo", Some("ada".into()), 1),
        vec!["doing"]
    );
}
```

## 5. Testing Scoped & Host-Resolved Async Validation Without Tokio

You do not need Postgres or Tokio to test `#[export] pub trait` async resolvers or `scope(server, ...)` / `scope(client, ...)` rules. Implement your resolver trait on an in-memory fake struct using `#[pactum::async_trait]` and poll the future with `futures_executor::block_on` (as a `[dev-dependencies]` crate) or a small zero-dependency `block_on` helper:

```rust
use pactum::{async_trait, validate_model_scoped, Client, Error, Format};
use todos_contract::{
    decode_create_user_body_server_async, CreateUserBody, UserStore,
};

#[derive(Default)]
struct MockUserStore {
    taken: Vec<String>,
    fail_host: bool,
}

#[async_trait]
impl UserStore for MockUserStore {
    async fn email_available(&self, email: &str) -> Result<bool, Error> {
        if self.fail_host {
            return Err(Error::host("DB_DOWN", "connection pool exhausted"));
        }
        Ok(!self.taken.iter().any(|e| e == email))
    }
}

#[test]
fn server_async_scope_distinguishes_invalid_from_host_error() {
    let raw = br#"{"email":"  Taken@Acme.Dev ","displayName":"Ada"}"#;

    // Domain failure -> Error::Invalid (422)
    let store = MockUserStore {
        taken: vec!["taken@acme.dev".into()],
        fail_host: false,
    };
    let err = futures_executor::block_on(decode_create_user_body_server_async(
        raw,
        Format::Json,
        &store,
    ))
    .unwrap_err();
    assert!(matches!(err, Error::Invalid { .. }));
    assert_eq!(err.code(), "EMAIL_TAKEN");

    // Infrastructure failure -> Error::Host (502/503)
    let broken = MockUserStore {
        taken: vec![],
        fail_host: true,
    };
    let host_err = futures_executor::block_on(decode_create_user_body_server_async(
        raw,
        Format::Json,
        &broken,
    ))
    .unwrap_err();
    assert!(matches!(host_err, Error::Host { .. }));

    // Client scope runs synchronously without any resolver
    let short_name = CreateUserBody {
        email: "new@acme.dev".into(),
        display_name: "A".into(),
    };
    assert!(validate_model_scoped::<Client, _>(short_name).is_err());
}
```

> **Note:** When testing feature-gated scopes (`feature = "server"`, `feature = "client"`), pass `--features server,client` to `cargo test -p <your-contract>` so both scoped surfaces are compiled and verified.

## 6. Testing Routes, Catalogs & Schema Snapshots

Verify typed `Endpoint` path formatting (including path-traversal rejection), OpenAPI 3.1 output, and generated TypeScript declarations so schemas never drift silently from your checked-in artifacts:

```rust
use kanban_contract::{contract_openapi_json, Endpoint};

#[test]
fn routes_reject_traversal_and_openapi_contains_paths() {
    assert_eq!(
        Endpoint::DeleteCard.format_path(&["42"]).unwrap(),
        "/api/cards/42"
    );
    assert!(Endpoint::DeleteCard.format_path(&["../admin"]).is_err());

    let openapi = contract_openapi_json().unwrap();
    assert!(openapi.contains("\"openapi\": \"3.1.0\""));
    assert!(openapi.contains("\"/api/cards/{id}\""));
}
```

Snapshot-test generated TypeScript declarations (pattern from `examples/peer-chat/contract/tests/roundtrip.rs`):

```rust
#[test]
fn generated_typescript_contract_matches_snapshot() {
    let actual = peer_chat_contract::contract_typescript().unwrap();
    let ts_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../backend-node/src/contract.generated.d.ts");
    if std::env::var("PACTUM_UPDATE_TS").as_deref() == Ok("1") {
        std::fs::write(&ts_path, &actual).unwrap();
    }
    let expected = std::fs::read_to_string(&ts_path).unwrap();
    assert_eq!(actual, expected, "re-run with PACTUM_UPDATE_TS=1 to update");
}
```

## 7. Full CI Verification Gate

Combine unit tests, doctests, scoped feature tests, zero-IO purity checks, and breaking-change diffs in one fast CI pipeline:

```bash
# Run workspace tests, doctests, and scoped feature tests
cargo test --workspace
cargo test --doc --workspace
cargo test -p todos-contract --features boltffi,server,client

# Enforce zero-IO contract boundaries and skill spec
cargo pactum check

# Fail CI on breaking wire or schema changes against main
cargo pactum diff --against main -p bookings-contract
```
