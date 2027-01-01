//! Pactum codecs, errors, correlated envelopes, and contract catalog primitives.
//!
//! This crate stays strictly free of IO, async runtimes, and HTTP frameworks.
//!
//! # Modules
//!
//! - [`catalog`]: `ContractCatalog`, `Operation`, `OperationSpec`, `RouteMeta`, and frame limits.
//! - [`codec`]: Symmetric `encode` / `decode` (sync, scoped, and host-resolved async) over `Format::Json` and `Format::Binary` (MessagePack).
//! - [`envelope`]: Opt-in correlated WebSocket envelopes (`ClientEnvelope`, `ServerEnvelope`).
//! - [`error`]: `Error` (`FrameTooLarge`, `Codec`, `Invalid`, `Host`).
//! - [`path`]: Compile-time/runtime route template parsing and 7 `PathStyle` renderers.
//! - [`peek`]: Bounded streaming pre-decode inspection (`peek_string_field`).
//! - `idl`, `json_schema`, `typescript` (`feature = "json"`): IDL JSON, JSON Schema Draft 2020-12, OpenAPI 3.1, Agent Tools, `.d.ts`, and `pactum-client` codegen.
//!
//! # Feature Flags
//!
//! | Feature | Default | Enables |
//! |---|---|---|
//! | `json` | Yes | `serde_json` JSON codec + IDL / JSON Schema / OpenAPI 3.1 / TypeScript renderers |
//! | `msgpack` | Yes | `rmp-serde` MessagePack named-map codec (`Format::Binary`) |
//!
//! See the full guide at <https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/codecs-and-schemas.md>.
//!
//! ```rust
//! use pactum_core::{parse_path_template, render_owned_segments, OperationSpec, PathStyle};
//!
//! let segs = parse_path_template("/items/{id}").unwrap();
//! assert_eq!(render_owned_segments(&segs, PathStyle::ColonStar), "/items/:id");
//!
//! let op = OperationSpec::new("get_item", None, "ItemView")
//!     .with_route("GET", "/items/{id}", Some(200))
//!     .with_errors(vec![404]);
//! assert_eq!(op.errors, vec![404]);
//! ```

pub mod catalog;
pub mod codec;
pub mod envelope;
pub mod error;
#[cfg(feature = "json")]
pub mod idl;
#[cfg(feature = "json")]
pub mod json_schema;
pub mod path;
pub mod peek;
#[cfg(feature = "json")]
pub mod typescript;

pub use catalog::{ContractCatalog, Operation, OperationSpec, RouteMeta, DEFAULT_MAX_FRAME_BYTES};
pub use codec::{
    decode, decode_async, decode_async_in, decode_async_in_with, decode_async_with,
    decode_scoped, decode_scoped_with, decode_with, encode, encode_scoped, encode_scoped_with,
    encode_with, validate_model, validate_model_async, validate_model_async_in,
    validate_model_async_in_with, validate_model_async_with, validate_model_scoped,
    validate_model_scoped_with, validate_model_with, Format, WireFormat,
};
pub use envelope::{ClientEnvelope, ServerEnvelope};
pub use error::{Error, PactumError};
#[cfg(feature = "json")]
pub use idl::render_idl_json;
#[cfg(feature = "json")]
pub use json_schema::{
    render_agent_tools_json, render_json_schema, render_openapi_json, RouteBinding,
};
#[cfg(feature = "json")]
pub use typescript::{
    render_typescript, render_typescript_client, render_typescript_client_with,
    render_typescript_with, TypeScriptClientOptions, TypeScriptOptions, DEFAULT_TS_RUNTIME_IMPORT,
};
pub use path::{
    format_segments, parse_path_template, render_owned_segments, render_segments, PathSegment,
    PathSegmentMeta, PathStyle,
};
pub use peek::{peek_string_field, peek_string_field_bounded, DEFAULT_PEEK_MAX_BYTES};
