use serde::{Deserialize, Serialize};
use thiserror::Error;
use wire_annotations::FieldViolation;

/// Contract-level failure: frame size, codec, or validation.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WireError {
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
        violations: Vec<FieldViolation>,
    },
}

impl WireError {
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

    pub fn violations(&self) -> &[FieldViolation] {
        match self {
            Self::Invalid { violations, .. } => violations,
            _ => &[],
        }
    }

    pub fn from_violations(violations: Vec<FieldViolation>) -> Self {
        let reason = violations
            .first()
            .map(|v| v.reason.clone())
            .unwrap_or_else(|| "validation failed".to_string());
        let code = violations
            .first()
            .map(|v| v.code.clone())
            .unwrap_or_else(|| "INVALID".to_string());
        Self::Invalid {
            code,
            reason,
            violations,
        }
    }
}
