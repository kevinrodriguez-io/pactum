# Annotations (Model & Composable Rules)

Available directly from `pactum` (or standalone `pactum-annotations` with zero codec/UniFFI dependencies).

## Traits

- `Normalize` — mutate into canonical form before checks (runs `#[norm]` -> `#[check(rule = ...)]` normalizers -> `each`/`values` element normalizers -> `nested`).
- `Validate` / `validate_with(&ValidationContext)` — accumulate shared `FieldIssue`s using wire keys (`#[serde(rename_all)]` / `#[serde(rename)]`). The text field is `reason`.
- `ScopedValidate<Scope>` (`Server`, `Client`, or custom ZST) — runs shared + scope-specific synchronous checks and propagates through `#[check(nested)]`.
- `AsyncValidate<R, Scope = ()>` — runs sync validation first, then awaits scope-matching async checks via resolver `&R`, returning `AsyncValidationError::Issues` or `Host(HostError)`.
- `DescribeModel` — static `ModelSchema` for catalogs, IDL, JSON Schema, OpenAPI 3.1, and TypeScript declaration codegen (reads `#[serde(tag, content, untagged, skip_serializing_if)]`, tuple variants, and container or field `#[pactum(ts_type = "...")]` overrides for custom `Serialize` models and `#[serde(with = "...")]` fields).

## `#[norm(...)]`

`trim`, `lowercase`, `uppercase`, `strip_whitespace`, `clamp(min = …, max = …)` (any integer or float via `ClampNum`), `with = fn_or_closure` (`Fn(&mut T)`), `rule = path`.

## `#[check(...)]`

| Kind | Example |
|---|---|
| string | `string(min = 1, max = 32)`, `unit = "chars" \| "bytes" \| "utf16"` |
| text shape | `non_empty`, `ascii`, `alphanumeric`, `digits`, `slug`, `charset("a-z0-9_-")`, `starts_with("x")`, `ends_with("y")`, `one_of("a", "b")` |
| identifiers / web | `uuid`, `url`, `https_url`, `email` (pair with `#[norm(trim, lowercase)]`) |
| network / versions | `ipv4`, `ipv6`, `ip` (either), `hostname` (RFC 1123), `semver` (strict SemVer 2.0.0), `hex` (non-empty ASCII hex digits) — IO-free, mapped to JSON Schema `format` / `pattern` |
| phone | `phone`, `phone(locale = "US")`, `phone(locale = self.country_code)` |
| numbers | `number(min, max, gt, lt, multiple_of)`, `positive`, `non_negative`, `finite` (all int + float types) |
| dates | `date(ymd)`, `date(rfc3339)` (strict `Z` or `±HH:MM`), `timestamp_ms(after_now, before_now, min, max)` |
| collections & maps | `list(min, max, unique)`, `each(norm(...), check(...))`, `keys(...)`, `values(...)`, `nested`, `async_nested` |
| combinators | `any(email, phone)`, `not(one_of("admin", "root"))` |
| bool | `bool(is_true)` |
| arbitrary fn / closure | `with = fn_path` (`bool`, `Result<(), E>`, or `Result<bool, E>` via `IntoSyncError`) or `with(\|v: &str\| !v.contains(".."), code = "NO_DOTDOT", reason = "...")` |
| named pipeline | `rule = path::to::rule` (from `define_rule!` or `#[pactum_rule(code = "…")]`) |
| scoped (sync or async) | `server(not(ends_with("@corp.local")))`, `client(string(min = 12))`, `scope(admin, ...)` |
| host-resolved async | `resolve(email_available, code = "EMAIL_TAKEN", reason = "...")`, `resolve(server::email_available, ...)`, `async_with(fn_expr, ...)`, `async_rule = my_async_rule` |

## Model shapes, docs & deprecation

- **Newtype, `#[serde(transparent)]` & unit structs:** `struct HostId(#[norm(trim)] #[check(hostname)] String);` and single-active-field `#[serde(transparent)]` structs derive `Model`; issues surface at the parent field and the schema kind is `newtype`. Unit structs (`struct Ping;`) also derive `Model`.
- **`#[serde(default)]`, `#[serde(flatten)]`, `#[serde(skip)]` & `rename_all_fields`:** field- or container-level `#[serde(default)]` marks fields optional in schemas; `#[serde(skip)]`, `skip_serializing`, `skip_deserializing`, enum `#[serde(rename_all_fields = "...")]`, and `rename(serialize = ..., deserialize = ...)` follow exact `serde` wire rules; `#[serde(flatten)]` with `#[check(nested)]` flattens a nested model's schema and validation keys into the parent.
- **Built-in std types:** `NonZero*` integers, `IpAddr` / `Ipv4Addr` / `Ipv6Addr`, `Cow<'_, T>`, `Box` / `Rc` / `Arc`, `VecDeque`, `HashSet` / `BTreeSet`, `HashMap` / `BTreeMap`, tuples, and `[T; N]` implement all validation traits and JSON Schema / TypeScript mappings.
- **`///` doc comments** on models, fields, variants, and commands become `doc` in `ModelSchema` and render as JSON Schema `description` / TypeScript JSDoc.
- **`#[deprecated]`** or **`#[pactum(deprecated)]`** (container, field, variant) sets `deprecated: true` in schemas and `@deprecated` in TypeScript.

## Scoped & Async Model Validation

```rust
#[pactum::export]
pub trait UserDb {
    async fn email_not_exists(&self, email: &str) -> Result<bool, pactum::Error>;
}

#[pactum::export(scope(server, resolver = UserDb, feature = "server"))]
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, pactum::Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserBody {
    #[norm(trim, lowercase)]
    #[check(email)] // shared: runs on both client and server
    #[check(server(resolve(email_not_exists, code = "EMAIL_TAKEN", reason = "email taken")))]
    pub email: String,
}
```

- Field-level async checks skip fields that already failed sync validation (override with `always = true`).
- Custom scopes use `scope(name, resolver = ..., feature = "...", scope_type = MyScope)` (or `type = MyScope`; defaults to generating `{Model}{Scope}Scope`).
- `Error::Host` short-circuits immediately; domain `FieldIssue`s aggregate across fields into `Error::Invalid`.
- `#[pactum_rule(code = "...")]` supports `pub async fn my_rule<R: MyResolver + ?Sized>(val: &str, resolver: &R) -> Result<bool, Error>`.
- `#[constraint(async_with(fn_expr), code = "...", field = "...", reason = "...", scope = "server")]` and `#[constraint(resolve(server::method), ...)]` support cross-field async constraints.

## Composable pipelines (`define_rule!`)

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

Fields stay plain `String` across UniFFI/NAPI, `handle::parse(val)` runs standalone, and `ModelSchema` + JSON Schema receive the full expanded bounds and normalizers.

## `#[constraint(...)]`

Cross-field boolean on structs, enums, or individual enum variants:

```rust
#[constraint(
    self.end_at_ms > self.start_at_ms,
    code = "INVALID_WINDOW",
    field = "endAtMs",
    reason = "end time must be after start time"
)]
```
