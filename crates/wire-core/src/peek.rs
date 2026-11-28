use crate::error::WireError;

/// Read one top-level string field without validating the rest of the payload.
///
/// Hosts use this when a refusal still needs to name the caller's `id`.
pub fn peek_string_field(
    bytes: &[u8],
    format: crate::codec::WireFormat,
    field: &str,
) -> Result<Option<String>, WireError> {
    match format {
        #[cfg(feature = "json")]
        crate::codec::WireFormat::Json => {
            let value: serde_json::Value =
                serde_json::from_slice(bytes).map_err(|err| WireError::Codec {
                    reason: err.to_string(),
                })?;
            Ok(value
                .as_object()
                .and_then(|obj| obj.get(field))
                .and_then(|v| v.as_str())
                .map(str::to_string))
        }
        #[cfg(not(feature = "json"))]
        crate::codec::WireFormat::Json => Err(WireError::Codec {
            reason: "json feature is disabled".into(),
        }),
        #[cfg(feature = "msgpack")]
        crate::codec::WireFormat::Binary => {
            let map: std::collections::BTreeMap<String, PeekVal> =
                rmp_serde::from_slice(bytes).map_err(|err| WireError::Codec {
                    reason: err.to_string(),
                })?;
            Ok(match map.get(field) {
                Some(PeekVal::Str(s)) => Some(s.clone()),
                _ => None,
            })
        }
        #[cfg(not(feature = "msgpack"))]
        crate::codec::WireFormat::Binary => Err(WireError::Codec {
            reason: "msgpack feature is disabled".into(),
        }),
    }
}

#[cfg(feature = "msgpack")]
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum PeekVal {
    Str(String),
    Other(serde::de::IgnoredAny),
}
