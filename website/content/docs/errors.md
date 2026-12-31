---
title: Error Reference & Wire Codes
description: pactum::Error, BoltFFI PactumBindError variants, HTTP status mapping, all built-in validation codes, and per-language catch examples.
section: Core Concepts
order: 10
keywords:
  - pactum error reference
  - pactumbinderror variants
  - fieldissue validation codes
  - invalid_email string_too_long list_not_unique
  - 422 validation error json schema rust
---

`pactum` separates **domain validation failures** (which aggregate across all fields and map to `422 Unprocessable Entity`) from **infrastructure/codec failures** (which short-circuit and map to `400`, `413`, or `502`/`503`).

## 1. Core Error Types

### Rust (`pactum::Error`)

| Variant | Fields | `err.code()` | Default HTTP Status (`pactum-axum`) |
|---|---|---|---|
| `Error::Invalid` | `code`, `reason`, `issues: Vec<FieldIssue>` | `code` (first issue's code or custom) | `422 Unprocessable Entity` |
| `Error::Host` | `code`, `reason` | `code` | `503 Service Unavailable` (hosts may also use `502`) |
| `Error::Codec` | `reason` | `"CODEC"` | `400 Bad Request` |
| `Error::FrameTooLarge` | `reason`, `max_frame_bytes`, `actual_bytes` | `"FRAME_TOO_LARGE"` | `413 Payload Too Large` |

Each entry in `issues` is a `FieldIssue { field, code, reason }`:
- `field`: the **wire key** (e.g., `"endAtMs"`, `"tags[1]"`, `"matrix[0][1]"`), or `"body"` for a whole-object error.
- `code`: stable machine-readable code (`"INVALID_EMAIL"`, `"INVALID_WINDOW"`, etc.).
- `reason`: human-readable message (named `reason` rather than `message` so BoltFFI Kotlin exceptions never collide with `Throwable.message`).

### BoltFFI (`PactumBindError` / `PactumIssue`)

`pactum::setup_boltffi!()` generates `PactumBindError` with the exact same four variants (`FrameTooLarge`, `Codec`, `Invalid`, `Host`) and `PactumIssue { field, code, reason }`.

### JSON Error Payload (`422`)

```json
{
  "code": "INVALID_WINDOW",
  "reason": "end time must be after start time",
  "issues": [
    {
      "field": "reachAt",
      "code": "ANY_FAILED",
      "reason": "must satisfy at least one rule"
    },
    {
      "field": "endAtMs",
      "code": "INVALID_WINDOW",
      "reason": "end time must be after start time"
    }
  ]
}
```

## 2. Built-in Validation Error Codes

All machine codes emitted by `pactum-annotations` and `pactum-syntax`:

### Strings & Text Shapes

| Code | Emitted by |
|---|---|
| `STRING_TOO_SHORT` | `string(min = ...)` |
| `STRING_TOO_LONG` | `string(max = ...)` |
| `STRING_EMPTY` | `non_empty` |
| `STRING_NOT_ASCII` | `ascii` |
| `STRING_NOT_ALPHANUMERIC` | `alphanumeric` |
| `STRING_NOT_DIGITS` | `digits` |
| `STRING_PREFIX` | `starts_with("...")` |
| `STRING_SUFFIX` | `ends_with("...")` |
| `STRING_ONE_OF` | `one_of("a", "b", ...)` |
| `STRING_INVALID_CHARSET` | `charset("...")` |

### Formats, Identifiers & Contact

| Code | Emitted by |
|---|---|
| `INVALID_EMAIL` | `email` |
| `INVALID_PHONE` | `phone` / `phone(locale = ...)` |
| `INVALID_PHONE_LOCALE` | `phone(locale = self.country_code)` with unknown region |
| `INVALID_UUID` | `uuid` |
| `INVALID_URL` | `url` / `https_url` |
| `INVALID_SLUG` | `slug` |
| `INVALID_HOSTNAME` | `hostname` |
| `INVALID_IP` | `ip` |
| `INVALID_IPV4` | `ipv4` |
| `INVALID_IPV6` | `ipv6` |
| `INVALID_SEMVER` | `semver` |
| `INVALID_HEX` | `hex` |
| `INVALID_DATE` | `date(ymd)` / `date(rfc3339)` |

### Numbers, Booleans, Collections & Timestamps

| Code | Emitted by |
|---|---|
| `NUMBER_TOO_SMALL` | `number(min = ...)` |
| `NUMBER_TOO_LARGE` | `number(max = ...)` |
| `NUMBER_NOT_GT` | `number(gt = ...)` |
| `NUMBER_NOT_LT` | `number(lt = ...)` |
| `NUMBER_NOT_MULTIPLE` | `number(multiple_of = ...)` |
| `NUMBER_NOT_POSITIVE` | `positive` |
| `NUMBER_NEGATIVE` | `non_negative` |
| `NUMBER_NOT_FINITE` | `finite` |
| `BOOL_NOT_TRUE` | `bool(is_true)` |
| `LIST_TOO_SHORT` | `list(min = ...)` |
| `LIST_TOO_LONG` | `list(max = ...)` |
| `LIST_NOT_UNIQUE` | `list(unique)` |
| `TIMESTAMP_TOO_SMALL` | `timestamp_ms(min = ...)` |
| `TIMESTAMP_TOO_LARGE` | `timestamp_ms(max = ...)` |
| `TIMESTAMP_NO_CONTEXT` | `after_now` / `before_now` without `ValidationContext.now_ms` |
| `TIMESTAMP_NOT_AFTER_NOW` | `timestamp_ms(after_now)` |
| `TIMESTAMP_NOT_BEFORE_NOW` | `timestamp_ms(before_now)` |

### Combinators & Codec Fallback Codes

| Code | Emitted by |
|---|---|
| `ANY_FAILED` | `any(...)` when no branch succeeds |
| `NOT_FAILED` | `not(...)` when the negated check succeeds |
| `INVALID` | `Error::from_issues(vec![])` fallback |
| `CODEC` | `Error::Codec` (malformed JSON/MessagePack, trailing bytes, depth > 128) |
| `FRAME_TOO_LARGE` | `Error::FrameTooLarge` (input or encoded output exceeds `max_frame_bytes`) |

Custom `#[constraint]`, `#[check(with(...))]`, `#[check(resolve(...))]`, and `#[pactum_rule(code = "...")]` checks emit whatever `code` string you specify.

## 3. Catching `PactumBindError` Across Languages

**TypeScript (Browser & Node.js BoltFFI WASM):**

```ts
import { PactumBindErrorException } from "./generated/todos_contract";

try {
  const bytes = encodeCreateUserBodyClientHost(body, HostFormat.Json);
} catch (error) {
  if (error instanceof PactumBindErrorException) {
    switch (error.value.tag) {
      case "Invalid":
        console.error(error.value.code, error.value.reason, error.value.issues);
        break;
      case "Host":
        console.error("host failure:", error.value.code, error.value.reason);
        break;
      case "Codec":
      case "FrameTooLarge":
        console.error(error.value.tag, error.value.reason);
        break;
    }
  }
}
```

**Python (BoltFFI C-extension wheel):**

```python
try:
    body = await contract.decode_create_user_body_server_async_host(raw, FORMAT, USER_STORE)
except contract.PactumBindErrorException as exc:
    error = exc.error
    if isinstance(error, contract.PactumBindErrorInvalid):
        return Response(status_code=422, content=encode_error(error.code, error.reason))
    if isinstance(error, contract.PactumBindErrorHost):
        return Response(status_code=503, content=encode_error(error.code, error.reason))
```

**C# (.NET):**

```csharp
try
{
    var body = KanbanContract.DecodeCreateCardBodyHost(raw, HostFormat.Json);
}
catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)
{
    return Results.Bytes(
        KanbanContract.EncodeErrorViewHost(new ErrorView(invalid.Code, invalid.Reason), HostFormat.Json),
        "application/json",
        statusCode: StatusCodes.Status422UnprocessableEntity
    );
}
```

**Kotlin (Android / JVM):**

```kotlin
try {
    val bytes = encodePeerCommandHost(command, HostFormat.JSON)
} catch (err: PactumBindError.Invalid) {
    showError("${err.code}: ${err.reason}", err.issues)
} catch (err: PactumBindError.Host) {
    showRetryableError(err.reason)
}
```

**Swift (iOS / macOS):**

```swift
do {
    let bytes = try encodeGroupCommandHost(value: command, format: .json)
} catch let error as PactumBindError {
    switch error {
    case .invalid(let code, let reason, let issues):
        showError("\(code): \(reason)", issues: issues)
    case .host(let code, let reason):
        showRetryableError("\(code): \(reason)")
    case .codec(let reason), .frameTooLarge(let reason, _, _):
        showError(reason)
    }
}
```
