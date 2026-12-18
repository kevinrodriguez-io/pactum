---
title: Models, Rules & Validation
description: Two-phase Normalize and Validate pipelines, composable define_rule! blocks, #[check] catalog, #[constraint] invariants, and exact serde wire-key fidelity.
section: Core Concepts
order: 5
keywords:
  - rust validation library
  - zod for rust define_rule
  - rust normalization trim lowercase clamp
  - cross-field constraint rust serde
  - serde camelcase fieldissue wire keys
  - rust email phone uuid semver hostname validator
---

Available directly from `pactum` (or standalone `pactum-annotations` with zero codec or UniFFI dependencies).

## Two-Phase Pipeline

Both `encode` and `decode` run the exact same two-phase pipeline before returning a value or producing bytes:

1. **Normalize (`Normalize`):** Field `#[norm(...)]` -> `rule` normalizers -> collection `each(...)` / `values(...)` normalizers -> `#[check(nested)]` child normalization.
2. **Validate (`Validate`):** Field `#[check(...)]` -> `rule` checks -> collection element/key/value checks -> `nested` child validation -> struct/enum/variant `#[constraint(...)]`.

> **Strict separation:** Validators (`email`, `phone`, `date(rfc3339)`, etc.) do not implicitly trim whitespace. Pair them with `#[norm(trim)]` (or `norm(trim)` inside `define_rule!`) whenever leading/trailing whitespace should be stripped before validation.

## Core Traits

- `Normalize`: mutates values into canonical form before checks run.
- `Validate` / `validate_with(&ValidationContext)`: accumulates `FieldIssue`s using wire keys (`#[serde(rename_all)]` / `#[serde(rename)]`).
- `ScopedValidate<Scope>` (`Server`, `Client`, or custom ZST): runs shared + scope-specific synchronous checks and propagates through `#[check(nested)]`, `each`, `keys`, `values`, `any`, and `not`.
- `AsyncValidate<R, Scope = ()>`: runs sync validation first, then awaits scope-matching async checks via resolver `&R`.
- `DescribeModel`: static `ModelSchema` driving IDL, JSON Schema, OpenAPI 3.1, Agent Tools, and TypeScript generation.

## Normalizers (`#[norm(...)]`)

| Normalizer | Behavior |
|---|---|
| `trim` | Strips leading and trailing whitespace (in-place without reallocating on ASCII) |
| `lowercase` / `uppercase` | Case-folds strings canonically |
| `strip_whitespace` | Removes all whitespace characters |
| `clamp(min = …, max = …)` | Clamps any signed/unsigned integer or float via `ClampNum` (`f32` stays in `f32` precision) |
| `with = fn_or_closure` | Custom `Fn(&mut T)` normalizer |
| `rule = path` | Runs normalizers declared in a `define_rule!` pipeline |

## Checks (`#[check(...)]`)

| Category | Syntax & Examples |
|---|---|
| **Strings & length** | `string(min = 1, max = 32)`, `unit = "chars" \| "bytes" \| "utf16"` |
| **Text shapes** | `non_empty`, `ascii`, `alphanumeric`, `digits`, `slug`, `charset("a-z0-9_-")`, `starts_with("x")`, `ends_with("y")`, `one_of("a", "b")` |
| **Identifiers & web** | `uuid`, `url`, `https_url`, `email` (pair with `#[norm(trim, lowercase)]`) |
| **Network, versions & hex** | `ipv4`, `ipv6`, `ip`, `hostname` (RFC 1123), `semver` (strict SemVer 2.0.0), `hex` (zero-dependency, mapped to JSON Schema `format`/`pattern`) |
| **Phone** | `phone`, `phone(locale = "US")`, `phone(locale = self.country_code)` |
| **Numbers & booleans** | `number(min, max, gt, lt, multiple_of)`, `positive`, `non_negative`, `finite` (all int & float primitives), `bool(is_true)` |
| **Dates & timestamps** | `date(ymd)` (`CivilDate`), `date(rfc3339)` (strict `Z` or `±HH:MM`), `timestamp_ms(after_now, before_now, min, max)` (via `ValidationContext`) |
| **Collections & maps** | `list(min, max, unique)`, `each(norm(...), check(...))`, `keys(...)`, `values(...)`, `nested`, `async_nested` |
| **Combinators** | `any(email, phone)`, `not(one_of("admin", "root"))` |
| **Custom sync checks** | `with = fn_path` (`bool`, `Result<(), E>`, or `Result<bool, E>` via `IntoSyncError`) or `with(\|v: &str\| !v.contains(".."), code = "NO_DOTDOT", reason = "...")` |
| **Named rules** | `rule = path::to::rule` (from `define_rule!` or `#[pactum_rule(code = "...")]`) |
| **Scoped & async** | `server(...)`, `client(...)`, `scope(name, ...)`, `resolve(method \| scope::method, code = "...", reason = "...", always = true)`, `async_with(fn_expr)`, `async_rule = path` |

## Composable Pipelines (`define_rule!`)

Group normalizers and checks into reusable, composable rules while keeping struct fields plain Rust types (`String`, `i64`, etc.) across UniFFI and NAPI:

```rust
pactum::define_rule! {
    pub rule handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 24), charset("a-z0-9_-")),
    ];

    pub rule public_handle: String => [
        rule(handle),
        check(not(one_of("admin", "root"))),
    ];
}
```

`handle::parse(val)` also runs standalone, and `ModelSchema` + JSON Schema automatically receive the full expanded bounds and normalizers.

## Cross-Field Invariants (`#[constraint(...)]`)

Attach boolean or async invariants to structs, enums, or individual enum variants. Always set `field` to the **wire key** (e.g. `"endAtMs"` when `#[serde(rename_all = "camelCase")]` is active):

```rust
#[constraint(
    self.end_at_ms > self.start_at_ms,
    code = "INVALID_WINDOW",
    field = "endAtMs",
    reason = "end time must be after start time"
)]
```

Async cross-field constraints are also supported via `#[constraint(async_with(fn_expr), ...)]` and `#[constraint(resolve(server::method), ...)]`.

## Model Shapes, Serde Fidelity & Docs

- **Newtypes, `#[serde(transparent)]` & unit structs:** Single-field tuple structs (`struct HostId(#[norm(trim)] #[check(hostname)] String);`) and single-active-field `#[serde(transparent)]` structs derive `Model`, normalize/validate their inner payload, report issues at the parent field (`host`, `replicas[1]`), and render as `kind: "newtype"` (inner JSON Schema type, TypeScript type alias). Unit structs (`struct Ping;`) also derive `Model`.
- **`#[serde(default)]`, `#[serde(flatten)]`, `#[serde(skip)]` & `rename_all_fields`:** Field- or container-level `#[serde(default)]` marks fields optional in IDL, JSON Schema `required`, and TypeScript (`retries?: number`). `#[serde(flatten)]` with `#[check(nested)]` merges inner fields (`allOf` in JSON Schema, `{ ... } & Inner` in TypeScript) with flat issue keys; list flattened inner models in `contract!` `models: [...]`.
- **Standard-library types out of the box:** `NonZero*`, `IpAddr` / `Ipv4Addr` / `Ipv6Addr`, `Cow<'_, T>`, `Box` / `Rc` / `Arc`, `VecDeque`, `HashSet` / `BTreeSet`, `HashMap` / `BTreeMap` (including custom hashers), tuples, and `[T; N]` implement all validation traits and schema mappings.
- **Rust docs & deprecation:** `///` comments on models, fields, enum variants, command variants, and `contract!` operations flow into IDL `doc`, JSON Schema `description`, OpenAPI `summary`/`description`, Agent Tools `description`, and TypeScript JSDoc. `#[deprecated]` or `#[pactum(deprecated)]` emits `deprecated: true` and `@deprecated`.

> **Critical Serde Pitfall:** For internally tagged enums (`#[serde(tag = "command", rename_all = "camelCase")]`), Serde applies enum-level `rename_all` to variant tags only, not to fields inside struct variants. Add `#[serde(rename_all = "camelCase")]` to each struct variant with multi-word fields so `FieldIssue.field` and schemas match the wire JSON.
