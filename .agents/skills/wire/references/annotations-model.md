# Annotations (Model)

Standalone crate: `wire-annotations`. No codec, no UniFFI.

## Traits

- `Normalize` — mutate into canonical form before checks.
- `Validate` / `validate_with(&ValidationContext)` — accumulate `FieldViolation`s. The text field is `reason`.
- `DescribeModel` — static `ModelSchema` for the catalog and IDL.

## `#[norm(...)]`

`trim`, `lowercase`, `uppercase`, `strip_whitespace`, `clamp(min = …, max = …)` (i64 fields).

## `#[check(...)]`

| Kind | Example |
|---|---|
| string | `string(min = 1, max = 32)`, `unit = "chars" \| "bytes" \| "utf16"` |
| text shape | `non_empty`, `ascii`, `alphanumeric`, `digits`, `starts_with("x")`, `ends_with("y")`, `one_of("a", "b")` |
| email | `email` (pair with `#[norm(trim, lowercase)]`) |
| phone | `phone`, `phone(locale = "US")`, `phone(locale = self.country_code)` |
| numbers | `number(min, max, gt, lt, multiple_of)`, `positive`, `non_negative`, `finite` |
| dates | `date(ymd)`, `date(rfc3339)`, `timestamp_ms(after_now, before_now, min, max)` |
| collections | `list(min, max, unique)`, `nested` |
| bool | `bool(is_true)` |
| custom | `rule = pairing_code` with `#[wire_rule(code = "…")]` on a pure fn |

## `#[constraint(...)]`

Cross-field boolean on the type:

```rust
#[constraint(
    self.end_at_ms > self.start_at_ms,
    code = "INVALID_WINDOW",
    field = "end_at_ms",
    reason = "end time must be after start time"
)]
```

Each check and constraint becomes an `InvariantSpec` in the catalog. Hosts discover them; Rust still enforces them inside `decode` / `encode`.
