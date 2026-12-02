#[cfg(any(feature = "json", feature = "msgpack"))]
use std::fmt;

#[cfg(any(feature = "json", feature = "msgpack"))]
use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use crate::error::Error;

/// Default maximum frame size (512 KiB) accepted by [`peek_string_field`].
pub const DEFAULT_PEEK_MAX_BYTES: usize = 512 * 1024;

/// Read one top-level string field without allocating a full AST or validating the rest of the payload.
///
/// Enforces [`DEFAULT_PEEK_MAX_BYTES`] to prevent unbounded input processing on untrusted frames.
/// Hosts use this when a refusal still needs to name the caller's `id`.
pub fn peek_string_field(
    bytes: &[u8],
    format: crate::codec::Format,
    field: &str,
) -> Result<Option<String>, Error> {
    peek_string_field_bounded(bytes, format, field, DEFAULT_PEEK_MAX_BYTES)
}

/// Read one top-level string field with an explicit `max_frame_bytes` bound.
#[allow(unused_variables)]
pub fn peek_string_field_bounded(
    bytes: &[u8],
    format: crate::codec::Format,
    field: &str,
    max_frame_bytes: usize,
) -> Result<Option<String>, Error> {
    if bytes.len() > max_frame_bytes {
        return Err(Error::FrameTooLarge {
            reason: format!(
                "frame is {} bytes; limit is {max_frame_bytes}",
                bytes.len()
            ),
            max_frame_bytes: max_frame_bytes as u64,
            actual_bytes: bytes.len() as u64,
        });
    }
    match format {
        #[cfg(feature = "json")]
        crate::codec::Format::Json => {
            let mut de = serde_json::Deserializer::from_slice(bytes);
            let out = PeekRootSeed { field }
                .deserialize(&mut de)
                .map_err(|err| Error::Codec {
                    reason: err.to_string(),
                })?;
            de.end().map_err(|err| Error::Codec {
                reason: err.to_string(),
            })?;
            Ok(out)
        }
        #[cfg(not(feature = "json"))]
        crate::codec::Format::Json => Err(Error::Codec {
            reason: "json feature is disabled".into(),
        }),
        #[cfg(feature = "msgpack")]
        crate::codec::Format::Binary => {
            let mut cur = std::io::Cursor::new(bytes);
            let mut de = rmp_serde::Deserializer::new(&mut cur);
            de.set_max_depth(128);
            let out = PeekRootSeed { field }
                .deserialize(&mut de)
                .map_err(|err| Error::Codec {
                    reason: err.to_string(),
                })?;
            let consumed = cur.position() as usize;
            if consumed != bytes.len() {
                return Err(Error::Codec {
                    reason: format!(
                        "trailing bytes after MessagePack value ({} unread byte(s))",
                        bytes.len().saturating_sub(consumed)
                    ),
                });
            }
            Ok(out)
        }
        #[cfg(not(feature = "msgpack"))]
        crate::codec::Format::Binary => Err(Error::Codec {
            reason: "msgpack feature is disabled".into(),
        }),
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct PeekRootSeed<'a> {
    field: &'a str,
}

#[cfg(any(feature = "json", feature = "msgpack"))]
impl<'de, 'a> DeserializeSeed<'de> for PeekRootSeed<'a> {
    type Value = Option<String>;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(PeekRootVisitor { field: self.field })
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct PeekRootVisitor<'a> {
    field: &'a str,
}

#[cfg(any(feature = "json", feature = "msgpack"))]
impl<'de, 'a> Visitor<'de> for PeekRootVisitor<'a> {
    type Value = Option<String>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a map/object or ignorable value")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut found: Option<String> = None;
        let mut seen_target = false;
        while let Some(matched) = map.next_key_seed(KeyMatchSeed { target: self.field })? {
            if matched {
                if seen_target {
                    return Err(serde::de::Error::custom(format!(
                        "duplicate field `{}`",
                        self.field
                    )));
                }
                seen_target = true;
                found = map.next_value_seed(OptStringSeed)?;
            } else {
                let _ = map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(found)
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(None)
    }

    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i128<E>(self, _v: i128) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u128<E>(self, _v: u128) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_str<E>(self, _v: &str) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bytes<E>(self, _v: &[u8]) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }

    fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        let _ = <IgnoredAny as serde::Deserialize<'de>>::deserialize(deserializer)?;
        Ok(None)
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct KeyMatchSeed<'a> {
    target: &'a str,
}

#[cfg(any(feature = "json", feature = "msgpack"))]
impl<'de, 'a> DeserializeSeed<'de> for KeyMatchSeed<'a> {
    type Value = bool;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(KeyMatchVisitor {
            target: self.target,
        })
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct KeyMatchVisitor<'a> {
    target: &'a str,
}

#[cfg(any(feature = "json", feature = "msgpack"))]
impl<'de, 'a> Visitor<'de> for KeyMatchVisitor<'a> {
    type Value = bool;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a map key")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(v == self.target)
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E> {
        Ok(v == self.target)
    }

    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_i128<E>(self, _v: i128) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_u128<E>(self, _v: u128) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_bytes<E>(self, _v: &[u8]) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(false)
    }

    fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        let _ = <IgnoredAny as serde::Deserialize<'de>>::deserialize(deserializer)?;
        Ok(false)
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(false)
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(false)
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct OptStringSeed;

#[cfg(any(feature = "json", feature = "msgpack"))]
impl<'de> DeserializeSeed<'de> for OptStringSeed {
    type Value = Option<String>;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(OptStringVisitor)
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct OptStringVisitor;

#[cfg(any(feature = "json", feature = "msgpack"))]
impl<'de> Visitor<'de> for OptStringVisitor {
    type Value = Option<String>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an optional string value")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(Some(v.to_string()))
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E> {
        Ok(Some(v))
    }

    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i128<E>(self, _v: i128) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u128<E>(self, _v: u128) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bytes<E>(self, _v: &[u8]) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }

    fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        let _ = <IgnoredAny as serde::Deserialize<'de>>::deserialize(deserializer)?;
        Ok(None)
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(None)
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Format;

    #[cfg(feature = "json")]
    #[test]
    fn json_peek_cases_and_bounds() {
        let payload = br#"{"nested":{"id":"inner"},"count":42,"id":"req-1"}"#;
        assert_eq!(
            peek_string_field(payload, Format::Json, "id").unwrap(),
            Some("req-1".to_string())
        );
        assert_eq!(
            peek_string_field(payload, Format::Json, "missing").unwrap(),
            None
        );
        assert_eq!(
            peek_string_field(payload, Format::Json, "count").unwrap(),
            None
        );
        assert_eq!(
            peek_string_field(payload, Format::Json, "nested").unwrap(),
            None
        );
        assert_eq!(peek_string_field(b"[1, 2, 3]", Format::Json, "id").unwrap(), None);
        assert_eq!(peek_string_field(b"123", Format::Json, "id").unwrap(), None);

        let err = peek_string_field_bounded(payload, Format::Json, "id", 8).unwrap_err();
        assert_eq!(err.code(), "FRAME_TOO_LARGE");
    }

    #[cfg(feature = "msgpack")]
    #[test]
    fn msgpack_peek_cases_and_bounds() {
        #[derive(serde::Serialize)]
        struct Nested<'a> {
            id: &'a str,
        }
        #[derive(serde::Serialize)]
        struct Frame<'a> {
            nested: Nested<'a>,
            count: u32,
            id: &'a str,
        }
        let bytes = rmp_serde::to_vec_named(&Frame {
            nested: Nested { id: "inner" },
            count: 7,
            id: "req-mp",
        })
        .unwrap();
        assert_eq!(
            peek_string_field(&bytes, Format::Binary, "id").unwrap(),
            Some("req-mp".to_string())
        );
        assert_eq!(
            peek_string_field(&bytes, Format::Binary, "missing").unwrap(),
            None
        );
        assert_eq!(
            peek_string_field(&bytes, Format::Binary, "count").unwrap(),
            None
        );
        let err = peek_string_field_bounded(&bytes, Format::Binary, "id", 4).unwrap_err();
        assert_eq!(err.code(), "FRAME_TOO_LARGE");

        let mut with_trailing = bytes.clone();
        with_trailing.push(0xc0);
        let trail_err = peek_string_field(&with_trailing, Format::Binary, "id").unwrap_err();
        assert!(trail_err.reason().contains("trailing bytes"));
    }

    #[cfg(feature = "json")]
    #[test]
    fn json_peek_rejects_duplicate_target_field() {
        let dup = br#"{"id":"victim","id":"attacker"}"#;
        let err = peek_string_field(dup, Format::Json, "id").unwrap_err();
        assert!(err.reason().contains("duplicate field"));
    }
}
