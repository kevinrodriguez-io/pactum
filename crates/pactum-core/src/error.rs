use serde::{Deserialize, Serialize};
use thiserror::Error;
use pactum_annotations::FieldIssue;

/// Contract-level failure: frame size, codec, or validation.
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
}

/// Alias for [`Error`] when disambiguation with `std::error::Error` is preferred.
pub type PactumError = Error;

impl Error {
    pub fn invalid(code: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::Invalid {
            code: code.into(),
            reason: reason.into(),
            issues: Vec::new(),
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
            Self::Invalid { code, .. } => code,
        }
    }

    pub fn reason(&self) -> &str {
        match self {
            Self::FrameTooLarge { reason, .. }
            | Self::Codec { reason }
            | Self::Invalid { reason, .. } => reason,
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
