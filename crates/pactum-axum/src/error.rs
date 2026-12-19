use axum::http::header::CONTENT_TYPE;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use pactum_annotations::{FieldIssue, Normalize, Validate, ValidationContext};
#[cfg(feature = "msgpack")]
use pactum_core::{encode, DEFAULT_MAX_FRAME_BYTES};
use pactum_core::{Error, Format};
use serde::Serialize;

#[cfg(feature = "msgpack")]
use crate::format::content_type_for;
use crate::format::CONTENT_TYPE_JSON;

#[derive(Serialize)]
struct ErrorWireBody<'a> {
    code: &'a str,
    reason: &'a str,
    issues: &'a [FieldIssue],
}

impl Normalize for ErrorWireBody<'_> {
    fn normalize(&mut self) {}
}

impl Validate for ErrorWireBody<'_> {
    fn validate_with(&self, _ctx: &ValidationContext) -> Result<(), Vec<FieldIssue>> {
        Ok(())
    }
}

/// Structured HTTP error response matching Pactum's `PactumErrorResponse` schema.
///
/// Automatically maps [`pactum_core::Error`] variants to HTTP status codes:
/// - [`Error::Invalid`] → `422 Unprocessable Entity`
/// - [`Error::FrameTooLarge`] → `413 Payload Too Large`
/// - [`Error::Codec`] → `400 Bad Request`
/// - [`Error::Host`] → `503 Service Unavailable`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PactumError {
    pub status: StatusCode,
    pub code: String,
    pub reason: String,
    pub issues: Vec<FieldIssue>,
    pub format: Format,
}

impl PactumError {
    /// Construct a `PactumError` with an explicit HTTP status, machine code, and reason.
    #[must_use]
    pub fn with_status(
        status: StatusCode,
        code: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            status,
            code: code.into(),
            reason: reason.into(),
            issues: Vec::new(),
            format: Format::Json,
        }
    }

    /// Construct a `400 Bad Request` error.
    #[must_use]
    pub fn bad_request(code: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::with_status(StatusCode::BAD_REQUEST, code, reason)
    }

    /// Construct a `401 Unauthorized` error.
    #[must_use]
    pub fn unauthorized(reason: impl Into<String>) -> Self {
        Self::with_status(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", reason)
    }

    /// Construct a `403 Forbidden` error.
    #[must_use]
    pub fn forbidden(reason: impl Into<String>) -> Self {
        Self::with_status(StatusCode::FORBIDDEN, "FORBIDDEN", reason)
    }

    /// Construct a `404 Not Found` error.
    #[must_use]
    pub fn not_found(reason: impl Into<String>) -> Self {
        Self::with_status(StatusCode::NOT_FOUND, "NOT_FOUND", reason)
    }

    /// Construct a `409 Conflict` error.
    #[must_use]
    pub fn conflict(reason: impl Into<String>) -> Self {
        Self::with_status(StatusCode::CONFLICT, "CONFLICT", reason)
    }

    /// Construct a `415 Unsupported Media Type` error.
    #[must_use]
    pub fn unsupported_media_type(reason: impl Into<String>) -> Self {
        Self::with_status(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            reason,
        )
    }

    /// Construct a `500 Internal Server Error`.
    #[must_use]
    pub fn internal(reason: impl Into<String>) -> Self {
        Self::with_status(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL", reason)
    }

    /// Override the wire format (`Format::Json` or `Format::Binary`) used to encode this error.
    #[must_use]
    pub fn with_format(mut self, format: Format) -> Self {
        self.format = format;
        self
    }

    /// Attach field-level validation issues.
    #[must_use]
    pub fn with_issues(mut self, issues: Vec<FieldIssue>) -> Self {
        self.issues = issues;
        self
    }
}

impl From<Error> for PactumError {
    fn from(err: Error) -> Self {
        match err {
            Error::Invalid {
                code,
                reason,
                issues,
            } => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code,
                reason,
                issues,
                format: Format::Json,
            },
            Error::FrameTooLarge { reason, .. } => Self {
                status: StatusCode::PAYLOAD_TOO_LARGE,
                code: "FRAME_TOO_LARGE".to_string(),
                reason,
                issues: Vec::new(),
                format: Format::Json,
            },
            Error::Codec { reason } => Self {
                status: StatusCode::BAD_REQUEST,
                code: "CODEC".to_string(),
                reason,
                issues: Vec::new(),
                format: Format::Json,
            },
            Error::Host { code, reason } => Self {
                status: StatusCode::SERVICE_UNAVAILABLE,
                code,
                reason,
                issues: Vec::new(),
                format: Format::Json,
            },
        }
    }
}

impl std::fmt::Display for PactumError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}): {}", self.code, self.status.as_u16(), self.reason)
    }
}

impl std::error::Error for PactumError {}

impl IntoResponse for PactumError {
    fn into_response(self) -> Response {
        let body = ErrorWireBody {
            code: &self.code,
            reason: &self.reason,
            issues: &self.issues,
        };

        #[cfg(feature = "msgpack")]
        if self.format == Format::Binary {
            if let Ok(bytes) = encode(
                ErrorWireBody {
                    code: &self.code,
                    reason: &self.reason,
                    issues: &self.issues,
                },
                Format::Binary,
                DEFAULT_MAX_FRAME_BYTES,
            ) {
                return (
                    self.status,
                    [(CONTENT_TYPE, content_type_for(Format::Binary))],
                    bytes,
                )
                    .into_response();
            }
        }

        let bytes = serde_json::to_vec(&body).unwrap_or_else(|_| {
            b"{\"code\":\"INTERNAL\",\"reason\":\"failed to serialize error\",\"issues\":[]}"
                .to_vec()
        });
        (self.status, [(CONTENT_TYPE, CONTENT_TYPE_JSON)], bytes).into_response()
    }
}
