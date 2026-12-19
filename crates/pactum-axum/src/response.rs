use axum::http::header::CONTENT_TYPE;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use pactum_annotations::{Normalize, Validate};
use pactum_core::{encode, Format, DEFAULT_MAX_FRAME_BYTES};
use serde::Serialize;

use crate::error::PactumError;
use crate::format::content_type_for;

/// Validated, normalized Pactum response that encodes to JSON or MessagePack.
#[derive(Debug, Clone)]
pub struct PactumResponse<T> {
    pub value: T,
    pub status: StatusCode,
    pub format: Format,
    pub max_frame_bytes: usize,
}

impl<T> PactumResponse<T> {
    /// Create a `200 OK` response encoded as JSON by default.
    #[must_use]
    pub const fn ok(value: T) -> Self {
        Self::with_status(StatusCode::OK, value)
    }

    /// Create a `201 Created` response encoded as JSON by default.
    #[must_use]
    pub const fn created(value: T) -> Self {
        Self::with_status(StatusCode::CREATED, value)
    }

    /// Create a response with an explicit HTTP [`StatusCode`].
    #[must_use]
    pub const fn with_status(status: StatusCode, value: T) -> Self {
        Self {
            value,
            status,
            format: Format::Json,
            max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
        }
    }

    /// Select the outgoing wire format (`Format::Json` or `Format::Binary`).
    #[must_use]
    pub const fn with_format(mut self, format: Format) -> Self {
        self.format = format;
        self
    }

    /// Override the maximum encoded frame size limit.
    #[must_use]
    pub const fn with_max_frame_bytes(mut self, max_frame_bytes: usize) -> Self {
        self.max_frame_bytes = max_frame_bytes;
        self
    }
}

impl<T> IntoResponse for PactumResponse<T>
where
    T: Serialize + Normalize + Validate,
{
    fn into_response(self) -> Response {
        match encode(self.value, self.format, self.max_frame_bytes) {
            Ok(bytes) => (
                self.status,
                [(CONTENT_TYPE, content_type_for(self.format))],
                bytes,
            )
                .into_response(),
            Err(err) => PactumError::internal(format!("response encoding failed: {err}"))
                .with_format(self.format)
                .into_response(),
        }
    }
}
