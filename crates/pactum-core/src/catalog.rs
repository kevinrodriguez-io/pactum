use serde::{Deserialize, Serialize};
use pactum_annotations::{CommandSpec, ModelSchema};

fn is_false(value: &bool) -> bool {
    !*value
}

/// Whole-contract discovery surface a host framework can walk at startup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractCatalog {
    pub name: String,
    pub version: String,
    pub commands: Vec<CommandSpec>,
    pub operations: Vec<OperationSpec>,
    pub events: Vec<String>,
    pub models: Vec<ModelSchema>,
}

/// HTTP-style operation: optional body type, response type, and optional passive route metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationSpec {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub body: Option<String>,
    pub response: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub path_params: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub headers: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub errors: Vec<u16>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub doc: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
}

/// Default maximum frame size (512 KiB) used by `Operation::MAX_FRAME_BYTES`.
pub const DEFAULT_MAX_FRAME_BYTES: usize = 512 * 1024;

/// Zero-IO, compile-time type descriptor for an HTTP operation declared in `pactum::contract!`.
///
/// Separate host adapter crates (such as `pactum-axum`) bind handlers against this trait so
/// HTTP method, path, body, path params, query, headers, response type, and status code are
/// enforced at compile time while keeping contract crates completely IO-free.
pub trait Operation {
    /// Request body model type, or `()` when the operation takes no body.
    type Body;
    /// Path parameters model type, or `()` when no `params` clause is declared.
    type Params;
    /// Query parameters model type, or `()` when no `query` clause is declared.
    type Query;
    /// Request headers model type, or `()` when no `headers` clause is declared.
    type Headers;
    /// Success response model type, or `()` for unit / `204 No Content` responses.
    type Response;

    /// Compile-time route metadata (`method`, `path`, `status`, `segments`, etc.).
    const ROUTE: RouteMeta;

    /// Maximum encoded/decoded frame size in bytes (defaults to 512 KiB).
    const MAX_FRAME_BYTES: usize = DEFAULT_MAX_FRAME_BYTES;
}

/// Compile-time HTTP route metadata emitted for `operations` with `@ METHOD "/path"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RouteMeta {
    pub name: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    /// `"METHOD /path"` pattern (directly compatible with Go 1.22+ `http.ServeMux`).
    pub pattern: &'static str,
    pub status: u16,
    /// Precomputed colon-style path (`/:id`, `/*rest`) for Express 5 / Gin / Hono / Fastify.
    pub colon_path: &'static str,
    /// Parsed segment AST (`Static` / `Param` / `Wildcard`) for custom router adapters.
    pub segments: &'static [crate::path::PathSegmentMeta],
}

impl OperationSpec {
    pub fn new(
        name: impl Into<String>,
        body: Option<String>,
        response: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            body,
            response: response.into(),
            method: None,
            path: None,
            status: None,
            path_params: None,
            query: None,
            headers: None,
            errors: Vec::new(),
            doc: None,
            deprecated: false,
        }
    }

    pub fn with_route(
        mut self,
        method: impl Into<String>,
        path: impl Into<String>,
        status: Option<u16>,
    ) -> Self {
        self.method = Some(method.into());
        self.path = Some(path.into());
        self.status = status;
        self
    }

    pub fn with_path_params(mut self, ty: impl Into<String>) -> Self {
        self.path_params = Some(ty.into());
        self
    }

    pub fn with_query(mut self, ty: impl Into<String>) -> Self {
        self.query = Some(ty.into());
        self
    }

    pub fn with_headers(mut self, ty: impl Into<String>) -> Self {
        self.headers = Some(ty.into());
        self
    }

    pub fn with_errors(mut self, errors: Vec<u16>) -> Self {
        self.errors = errors;
        self
    }

    pub fn with_doc(mut self, doc: impl Into<String>) -> Self {
        self.doc = Some(doc.into());
        self
    }

    pub fn with_deprecated(mut self, deprecated: bool) -> Self {
        self.deprecated = deprecated;
        self
    }
}

impl ContractCatalog {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            commands: Vec::new(),
            operations: Vec::new(),
            events: Vec::new(),
            models: Vec::new(),
        }
    }

    pub fn with_commands(mut self, commands: Vec<CommandSpec>) -> Self {
        self.commands = commands;
        self
    }

    pub fn with_operations(mut self, operations: Vec<OperationSpec>) -> Self {
        self.operations = operations;
        self
    }

    pub fn with_events(mut self, events: Vec<String>) -> Self {
        self.events = events;
        self
    }

    pub fn with_models(mut self, models: Vec<ModelSchema>) -> Self {
        self.models = models;
        self
    }
}
