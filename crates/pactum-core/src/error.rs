use serde::{Deserialize, Serialize};
use thiserror::Error;
use pactum_annotations::{
    AsyncCheckResult, AsyncValidationError, FieldIssue, HostError, IntoAsyncError,
};

/// Contract-level failure: frame size, codec, validation, or host resolver failure.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Error {
    #[error("{reason}")]
    FrameTooLarge {
        reason: String,
        max_frame_bytes: u64,
        actual_bytes: u64,
    },
    #[error("{reason}")]
    Codec { reason: String },
    #[error("{reason}")]
    Invalid {
        code: String,
        reason: String,
        issues: Vec<FieldIssue>,
    },
    #[error("{code}: {reason}")]
    Host { code: String, reason: String },
}

/// Alias for [`enum@Error`] when disambiguation with `std::error::Error` is preferred.
pub type PactumError = Error;

impl Error {
    pub fn invalid(code: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::Invalid {
            code: code.into(),
            reason: reason.into(),
            issues: Vec::new(),
        }
    }

    pub fn host(code: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::Host {
            code: code.into(),
            reason: reason.into(),
        }
    }

    pub fn field_invalid(
        field: impl Into<String>,
        code: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        let code = code.into();
        let reason = reason.into();
        Self::Invalid {
            code: code.clone(),
            reason: reason.clone(),
            issues: vec![FieldIssue {
                field: field.into(),
                code,
                reason,
            }],
        }
    }

    pub fn code(&self) -> &str {
        match self {
            Self::FrameTooLarge { .. } => "FRAME_TOO_LARGE",
            Self::Codec { .. } => "CODEC",
            Self::Invalid { code, .. } | Self::Host { code, .. } => code,
        }
    }

    pub fn reason(&self) -> &str {
        match self {
            Self::FrameTooLarge { reason, .. }
            | Self::Codec { reason }
            | Self::Invalid { reason, .. }
            | Self::Host { reason, .. } => reason,
        }
    }

    pub fn issues(&self) -> &[FieldIssue] {
        match self {
            Self::Invalid { issues, .. } => issues,
            _ => &[],
        }
    }

    pub fn from_issues(issues: Vec<FieldIssue>) -> Self {
        let reason = issues
            .first()
            .map(|v| v.reason.clone())
            .unwrap_or_else(|| "validation failed".to_string());
        let code = issues
            .first()
            .map(|v| v.code.clone())
            .unwrap_or_else(|| "INVALID".to_string());
        Self::Invalid {
            code,
            reason,
            issues,
        }
    }
}

impl From<HostError> for Error {
    fn from(err: HostError) -> Self {
        Self::Host {
            code: err.code,
            reason: err.reason,
        }
    }
}

impl From<AsyncValidationError> for Error {
    fn from(err: AsyncValidationError) -> Self {
        match err {
            AsyncValidationError::Issues(issues) => Self::from_issues(issues),
            AsyncValidationError::Host(err) => Self::from(err),
        }
    }
}

fn error_into_async_result(err: Error, field: &str) -> AsyncCheckResult {
    match err {
        Error::Invalid {
            code,
            reason,
            issues,
        } => {
            if issues.is_empty() {
                AsyncCheckResult::Issues(vec![FieldIssue::new(field, code, reason)])
            } else {
                AsyncCheckResult::Issues(
                    issues
                        .into_iter()
                        .map(|mut v| {
                            if v.field.is_empty() {
                                v.field = field.to_string();
                            }
                            v
                        })
                        .collect(),
                )
            }
        }
        Error::Host { code, reason } => AsyncCheckResult::Host(HostError::new(code, reason)),
        other => AsyncCheckResult::Host(HostError::new(other.code(), other.reason())),
    }
}

impl IntoAsyncError for Error {
    fn into_async_error_result(self, field: &str, _code: &str) -> AsyncCheckResult {
        error_into_async_result(self, field)
    }
}
