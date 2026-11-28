# Annotations (Model & Composable Rules)

Available directly from `pactum` (or standalone `pactum-annotations` with zero codec/UniFFI dependencies).

## Traits

- `Normalize` — mutate into canonical form before checks (runs `#[norm]` -> `#[check(rule = ...)]` normalizers -> `each`/`values` element normalizers -> `nested`).
- `Validate` / `validate_with(&ValidationContext)` — accumulate `FieldIssue`s using wire keys (`#[serde(rename_all)]` / `#[serde(rename)]`). The text field is `reason`.
- `DescribeModel` — static `ModelSchema` for catalogs, IDL, JSON Schema, and OpenAPI 3.1.

## `#[norm(...)]`

`trim`, `lowercase`, `uppercase`, `strip_whitespace`, `clamp(min = …, max = …)` (any integer or float via `ClampNum`), `with = fn_or_closure` (`Fn(&mut T)`), `rule = path`.

## `#[check(...)]`

| Kind | Example |
|---|---|
| string | `string(min = 1, max = 32)`, `unit = "chars" \| "bytes" \| "utf16"` |
| text shape | `non_empty`, `ascii`, `alphanumeric`, `digits`, `slug`, `charset("a-z0-9_-")`, `starts_with("x")`, `ends_with("y")`, `one_of("a", "b")` |
| identifiers / web | `uuid`, `url`, `https_url`, `email` (pair with `#[norm(trim, lowercase)]`) |
| phone | `phone`, `phone(locale = "US")`, `phone(locale = self.country_code)` |
| numbers | `number(min, max, gt, lt, multiple_of)`, `positive`, `non_negative`, `finite` (all int + float types) |
| dates | `date(ymd)`, `date(rfc3339)` (strict `Z` or `±HH:MM`), `timestamp_ms(after_now, before_now, min, max)` |
| collections & maps | `list(min, max, unique)`, `each(norm(...), check(...))`, `keys(...)`, `values(...)`, `nested` |
| combinators | `any(email, phone)`, `not(one_of("admin", "root"))` |
| bool | `bool(is_true)` |
| arbitrary fn / closure | `with = fn_path` or `with(\|v: &str\| !v.contains(".."), code = "NO_DOTDOT", reason = "...")` |
| named pipeline | `rule = path::to::rule` (from `define_rule!` or `#[pactum_rule(code = "…")]`) |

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
