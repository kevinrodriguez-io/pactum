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
        #[cfg(feature = "msgpack")]
        crate::codec::WireFormat::Binary => {
            let map: serde_json::Map<String, serde_json::Value> =
                rmp_serde::from_slice(bytes).map_err(|err| WireError::Codec {
                    reason: err.to_string(),
                })?;
            Ok(map.get(field).and_then(|v| v.as_str()).map(str::to_string))
        }
        #[cfg(not(feature = "msgpack"))]
        crate::codec::WireFormat::Binary => Err(WireError::Codec {
            reason: "msgpack feature is disabled".into(),
        }),
    }
}
