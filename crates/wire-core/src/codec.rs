use serde::{de::DeserializeOwned, Serialize};
use wire_annotations::{Normalize, Validate};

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

/// Normalize, validate, then serialize. Enforces `max_frame_bytes` on the output.
pub fn encode<T>(
    mut value: T,
    format: WireFormat,
    max_frame_bytes: usize,
) -> Result<Vec<u8>, WireError>
where
    T: Serialize + Normalize + Validate,
{
    value.normalize();
    value
        .validate()
        .map_err(WireError::from_violations)?;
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
        WireFormat::Json => serde_json::to_vec(&value).map_err(|err| WireError::Codec {
            reason: err.to_string(),
        })?,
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

/// Size-check, deserialize, normalize, validate.
pub fn decode<T>(
    bytes: &[u8],
    format: WireFormat,
    max_frame_bytes: usize,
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
        WireFormat::Json => serde_json::from_slice(bytes).map_err(|err| WireError::Codec {
            reason: err.to_string(),
        })?,
    };
    value.normalize();
    value
        .validate()
        .map_err(WireError::from_violations)?;
    Ok(value)
}

#[cfg(test)]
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
}
