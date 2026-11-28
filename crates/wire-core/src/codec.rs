use serde::{de::DeserializeOwned, Serialize};
use wire_annotations::{Normalize, Validate, ValidationContext};

use crate::error::WireError;

/// On-wire encoding. Binary is MessagePack named maps; Json is UTF-8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireFormat {
    Binary,
    Json,
}

impl WireFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Binary => "binary",
            Self::Json => "json",
        }
    }
}

/// Normalize and validate an in-memory value with the default context without encoding bytes.
pub fn validate_model<T>(value: T) -> Result<T, WireError>
where
    T: Normalize + Validate,
{
    validate_model_with(value, &ValidationContext::default())
}

/// Normalize and validate an in-memory value with `ctx` without encoding bytes.
pub fn validate_model_with<T>(mut value: T, ctx: &ValidationContext) -> Result<T, WireError>
where
    T: Normalize + Validate,
{
    value.normalize();
    value
        .validate_with(ctx)
        .map_err(WireError::from_issues)?;
    Ok(value)
}

/// Normalize, validate with default context, then serialize. Enforces `max_frame_bytes`.
pub fn encode<T>(
    value: T,
    format: WireFormat,
    max_frame_bytes: usize,
) -> Result<Vec<u8>, WireError>
where
    T: Serialize + Normalize + Validate,
{
    encode_with(value, format, max_frame_bytes, &ValidationContext::default())
}

/// Normalize, validate with `ctx`, then serialize. Enforces `max_frame_bytes` on the output.
pub fn encode_with<T>(
    mut value: T,
    format: WireFormat,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
) -> Result<Vec<u8>, WireError>
where
    T: Serialize + Normalize + Validate,
{
    value.normalize();
    value
        .validate_with(ctx)
        .map_err(WireError::from_issues)?;
    let bytes = match format {
        #[cfg(feature = "msgpack")]
        WireFormat::Binary => rmp_serde::to_vec_named(&value).map_err(|err| WireError::Codec {
            reason: err.to_string(),
        })?,
        #[cfg(not(feature = "msgpack"))]
        WireFormat::Binary => {
            return Err(WireError::Codec {
                reason: "msgpack feature is disabled".into(),
            })
        }
        #[cfg(feature = "json")]
        WireFormat::Json => serde_json::to_vec(&value).map_err(|err| WireError::Codec {
            reason: err.to_string(),
        })?,
        #[cfg(not(feature = "json"))]
        WireFormat::Json => {
            return Err(WireError::Codec {
                reason: "json feature is disabled".into(),
            })
        }
    };
    if bytes.len() > max_frame_bytes {
        return Err(WireError::FrameTooLarge {
            reason: format!(
                "encoded frame is {} bytes; limit is {max_frame_bytes}",
                bytes.len()
            ),
            max_frame_bytes: max_frame_bytes as u64,
            actual_bytes: bytes.len() as u64,
        });
    }
    Ok(bytes)
}

/// Size-check, deserialize, normalize, validate with default context.
pub fn decode<T>(
    bytes: &[u8],
    format: WireFormat,
    max_frame_bytes: usize,
) -> Result<T, WireError>
where
    T: DeserializeOwned + Normalize + Validate,
{
    decode_with(bytes, format, max_frame_bytes, &ValidationContext::default())
}

/// Size-check, deserialize, normalize, validate with `ctx`.
pub fn decode_with<T>(
    bytes: &[u8],
    format: WireFormat,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
) -> Result<T, WireError>
where
    T: DeserializeOwned + Normalize + Validate,
{
    if bytes.len() > max_frame_bytes {
        return Err(WireError::FrameTooLarge {
            reason: format!(
                "frame is {} bytes; limit is {max_frame_bytes}",
                bytes.len()
            ),
            max_frame_bytes: max_frame_bytes as u64,
            actual_bytes: bytes.len() as u64,
        });
    }
    let mut value: T = match format {
        #[cfg(feature = "msgpack")]
        WireFormat::Binary => rmp_serde::from_slice(bytes).map_err(|err| WireError::Codec {
            reason: err.to_string(),
        })?,
        #[cfg(not(feature = "msgpack"))]
        WireFormat::Binary => {
            return Err(WireError::Codec {
                reason: "msgpack feature is disabled".into(),
            })
        }
        #[cfg(feature = "json")]
        WireFormat::Json => serde_json::from_slice(bytes).map_err(|err| WireError::Codec {
            reason: err.to_string(),
        })?,
        #[cfg(not(feature = "json"))]
        WireFormat::Json => {
            return Err(WireError::Codec {
                reason: "json feature is disabled".into(),
            })
        }
    };
    value.normalize();
    value
        .validate_with(ctx)
        .map_err(WireError::from_issues)?;
    Ok(value)
}

#[cfg(all(test, feature = "json"))]
mod tests {
    use serde::{Deserialize, Serialize};
    use wire_annotations::WireModel;

    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
    struct Note {
        #[norm(trim)]
        #[check(string(min = 1, max = 32))]
        body: String,
    }

    #[test]
    fn json_round_trip() {
        let bytes = encode(
            Note {
                body: "  hi  ".into(),
            },
            WireFormat::Json,
            512_000,
        )
        .unwrap();
        let note: Note = decode(&bytes, WireFormat::Json, 512_000).unwrap();
        assert_eq!(note.body, "hi");
    }

    #[test]
    fn rejects_empty_body() {
        let err = encode(
            Note { body: "   ".into() },
            WireFormat::Json,
            512_000,
        )
        .unwrap_err();
        assert_eq!(err.code(), "STRING_TOO_SHORT");
    }

    #[test]
    fn context_validation_round_trip() {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, WireModel)]
        struct Scheduled {
            #[check(timestamp_ms(after_now))]
            at_ms: i64,
        }

        let ok = encode_with(
            Scheduled { at_ms: 200 },
            WireFormat::Json,
            512_000,
            &ValidationContext::with_now_ms(100),
        )
        .unwrap();
        let err = decode_with::<Scheduled>(
            &ok,
            WireFormat::Json,
            512_000,
            &ValidationContext::with_now_ms(300),
        )
        .unwrap_err();
        assert_eq!(err.code(), "TIMESTAMP_NOT_AFTER_NOW");
    }
}
