# Security Policy

## Supported Versions

| Version | Supported |
|---|---|
| `0.4.x` / `main` | Yes |
| `< 0.4` | No |

## Architectural Security Boundaries

- **Frame size bounds:** All decode helpers (`pactum::decode`, `decode_with`, `decode_scoped`, `decode_async`) enforce caller-supplied `max_frame_bytes` before deserializing untrusted payloads. `peek_string_field` enforces `DEFAULT_PEEK_MAX_BYTES` (`512 KiB`), and `peek_string_field_bounded` lets callers set stricter limits.
- **No-panic untrusted validation:** Validators and path template formatters (`check_rfc3339`, `check_email`, `parse_path_template`, `format_segments`, BoltFFI adapters) treat all input bytes and strings as untrusted and return structured errors instead of panicking.
- **Zero-IO contract crates:** Contract and logic crates do not link HTTP/database/filesystem/process drivers, keeping the BoltFFI/WASM surface minimal and deterministic (verified in CI by `cargo pactum check`).

## Reporting a Vulnerability

Please report suspected security vulnerabilities privately using GitHub Security Advisories on [`kevinrodriguez-io/pactum`](https://github.com/kevinrodriguez-io/pactum/security/advisories/new) rather than opening a public issue. Include reproduction steps, affected crate/version, and impact details so we can investigate and coordinate a fix promptly.
