use serde::{de::DeserializeOwned, Serialize};
use pactum_annotations::{
    AsyncValidate, Normalize, ScopedValidate, Validate, ValidationContext,
};

use crate::error::Error;

/// On-wire encoding. Binary is MessagePack named maps; Json is UTF-8.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Binary,
    Json,
}

/// Alias for [`Format`] kept for ergonomics when disambiguating.
pub type WireFormat = Format;

impl Format {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Binary => "binary",
            Self::Json => "json",
        }
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
struct LimitedWriter {
    buf: Vec<u8>,
    max: usize,
    total: usize,
}

#[cfg(any(feature = "json", feature = "msgpack"))]
impl LimitedWriter {
    fn new(max: usize) -> Self {
        Self {
            buf: Vec::with_capacity(max.min(256)),
            max,
            total: 0,
        }
    }
}

#[cfg(any(feature = "json", feature = "msgpack"))]
impl std::io::Write for LimitedWriter {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let new_total = self.total.saturating_add(data.len());
        if new_total <= self.max {
            self.buf.extend_from_slice(data);
        } else if self.buf.len() < self.max {
            let rem = self.max - self.buf.len();
            self.buf.extend_from_slice(&data[..rem]);
        }
        self.total = new_total;
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[allow(unused_variables)]
#[cfg_attr(not(any(feature = "json", feature = "msgpack")), allow(unreachable_code))]
fn serialize_framed<T: Serialize>(
    value: &T,
    format: Format,
    max_frame_bytes: usize,
) -> Result<Vec<u8>, Error> {
    #[cfg(any(feature = "json", feature = "msgpack"))]
    let mut writer = LimitedWriter::new(max_frame_bytes);

    match format {
        #[cfg(feature = "msgpack")]
        Format::Binary => {
            rmp_serde::encode::write_named(&mut writer, value).map_err(|err| Error::Codec {
                reason: err.to_string(),
            })?;
        }
        #[cfg(not(feature = "msgpack"))]
        Format::Binary => {
            return Err(Error::Codec {
                reason: "msgpack feature is disabled".into(),
            })
        }
        #[cfg(feature = "json")]
        Format::Json => {
            serde_json::to_writer(&mut writer, value).map_err(|err| Error::Codec {
                reason: err.to_string(),
            })?;
        }
        #[cfg(not(feature = "json"))]
        Format::Json => {
            return Err(Error::Codec {
                reason: "json feature is disabled".into(),
            })
        }
    }
    #[cfg(any(feature = "json", feature = "msgpack"))]
    {
        if writer.total > max_frame_bytes {
            return Err(Error::FrameTooLarge {
                reason: format!(
                    "encoded frame is {} bytes; limit is {max_frame_bytes}",
                    writer.total
                ),
                max_frame_bytes: max_frame_bytes as u64,
                actual_bytes: writer.total as u64,
            });
        }
        Ok(writer.buf)
    }
}

#[allow(unused_variables)]
fn deserialize_framed<T: DeserializeOwned>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
) -> Result<T, Error> {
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
        #[cfg(feature = "msgpack")]
        Format::Binary => {
            let mut cur = std::io::Cursor::new(bytes);
            let mut de = rmp_serde::Deserializer::new(&mut cur);
            de.set_max_depth(128);
            let val = T::deserialize(&mut de).map_err(|err| Error::Codec {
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
            Ok(val)
        }
        #[cfg(not(feature = "msgpack"))]
        Format::Binary => Err(Error::Codec {
            reason: "msgpack feature is disabled".into(),
        }),
        #[cfg(feature = "json")]
        Format::Json => serde_json::from_slice(bytes).map_err(|err| Error::Codec {
            reason: err.to_string(),
        }),
        #[cfg(not(feature = "json"))]
        Format::Json => Err(Error::Codec {
            reason: "json feature is disabled".into(),
        }),
    }
}

/// Normalize and validate an in-memory value with the default context without encoding bytes.
pub fn validate_model<T>(value: T) -> Result<T, Error>
where
    T: Normalize + Validate,
{
    validate_model_with(value, &ValidationContext::default())
}

/// Normalize and validate an in-memory value with `ctx` without encoding bytes.
pub fn validate_model_with<T>(mut value: T, ctx: &ValidationContext) -> Result<T, Error>
where
    T: Normalize + Validate,
{
    value.normalize();
    value
        .validate_with(ctx)
        .map_err(Error::from_issues)?;
    Ok(value)
}

/// Normalize and validate an in-memory value in `Scope` (`Server`, `Client`, etc.) with default context.
pub fn validate_model_scoped<S, T>(value: T) -> Result<T, Error>
where
    T: Normalize + ScopedValidate<S>,
{
    validate_model_scoped_with::<S, T>(value, &ValidationContext::default())
}

/// Normalize and validate an in-memory value in `Scope` with `ctx` without encoding bytes.
pub fn validate_model_scoped_with<S, T>(mut value: T, ctx: &ValidationContext) -> Result<T, Error>
where
    T: Normalize + ScopedValidate<S>,
{
    value.normalize();
    value
        .validate_scoped_with(ctx)
        .map_err(Error::from_issues)?;
    Ok(value)
}

/// Normalize, validate (sync + async) an in-memory value with default context and host `resolver`.
pub async fn validate_model_async<T, R>(value: T, resolver: &R) -> Result<T, Error>
where
    T: Normalize + AsyncValidate<R, ()>,
    R: ?Sized + Sync,
{
    validate_model_async_with(value, &ValidationContext::default(), resolver).await
}

/// Normalize, validate (sync + async) an in-memory value with `ctx` and host `resolver`.
pub async fn validate_model_async_with<T, R>(
    mut value: T,
    ctx: &ValidationContext,
    resolver: &R,
) -> Result<T, Error>
where
    T: Normalize + AsyncValidate<R, ()>,
    R: ?Sized + Sync,
{
    value.normalize();
    value
        .validate_async_with(ctx, resolver)
        .await
        .map_err(Error::from)?;
    Ok(value)
}

/// Normalize, validate (sync + async) in `Scope` with default context and host `resolver`.
pub async fn validate_model_async_in<S, T, R>(value: T, resolver: &R) -> Result<T, Error>
where
    T: Normalize + AsyncValidate<R, S>,
    R: ?Sized + Sync,
{
    validate_model_async_in_with::<S, T, R>(value, &ValidationContext::default(), resolver).await
}

/// Normalize, validate (sync + async) in `Scope` with `ctx` and host `resolver`.
pub async fn validate_model_async_in_with<S, T, R>(
    mut value: T,
    ctx: &ValidationContext,
    resolver: &R,
) -> Result<T, Error>
where
    T: Normalize + AsyncValidate<R, S>,
    R: ?Sized + Sync,
{
    value.normalize();
    value
        .validate_async_with(ctx, resolver)
        .await
        .map_err(Error::from)?;
    Ok(value)
}

/// Normalize, validate with default context, then serialize. Enforces `max_frame_bytes`.
pub fn encode<T>(
    value: T,
    format: Format,
    max_frame_bytes: usize,
) -> Result<Vec<u8>, Error>
where
    T: Serialize + Normalize + Validate,
{
    encode_with(value, format, max_frame_bytes, &ValidationContext::default())
}

/// Normalize, validate with `ctx`, then serialize. Enforces `max_frame_bytes` on the output.
pub fn encode_with<T>(
    mut value: T,
    format: Format,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
) -> Result<Vec<u8>, Error>
where
    T: Serialize + Normalize + Validate,
{
    value.normalize();
    value
        .validate_with(ctx)
        .map_err(Error::from_issues)?;
    serialize_framed(&value, format, max_frame_bytes)
}

/// Normalize, validate in `Scope` with default context, then serialize. Enforces `max_frame_bytes`.
pub fn encode_scoped<S, T>(
    value: T,
    format: Format,
    max_frame_bytes: usize,
) -> Result<Vec<u8>, Error>
where
    T: Serialize + Normalize + ScopedValidate<S>,
{
    encode_scoped_with::<S, T>(value, format, max_frame_bytes, &ValidationContext::default())
}

/// Normalize, validate in `Scope` with `ctx`, then serialize. Enforces `max_frame_bytes`.
pub fn encode_scoped_with<S, T>(
    mut value: T,
    format: Format,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
) -> Result<Vec<u8>, Error>
where
    T: Serialize + Normalize + ScopedValidate<S>,
{
    value.normalize();
    value
        .validate_scoped_with(ctx)
        .map_err(Error::from_issues)?;
    serialize_framed(&value, format, max_frame_bytes)
}

/// Size-check, deserialize, normalize, validate with default context.
pub fn decode<T>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + Validate,
{
    decode_with(bytes, format, max_frame_bytes, &ValidationContext::default())
}

/// Size-check, deserialize, normalize, validate with `ctx`.
pub fn decode_with<T>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + Validate,
{
    let mut value: T = deserialize_framed(bytes, format, max_frame_bytes)?;
    value.normalize();
    value
        .validate_with(ctx)
        .map_err(Error::from_issues)?;
    Ok(value)
}

/// Size-check, deserialize, normalize, validate in `Scope` with default context.
pub fn decode_scoped<S, T>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + ScopedValidate<S>,
{
    decode_scoped_with::<S, T>(bytes, format, max_frame_bytes, &ValidationContext::default())
}

/// Size-check, deserialize, normalize, validate in `Scope` with `ctx`.
pub fn decode_scoped_with<S, T>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + ScopedValidate<S>,
{
    let mut value: T = deserialize_framed(bytes, format, max_frame_bytes)?;
    value.normalize();
    value
        .validate_scoped_with(ctx)
        .map_err(Error::from_issues)?;
    Ok(value)
}

/// Size-check, deserialize, normalize, and run sync + async validation with default context.
pub async fn decode_async<T, R>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
    resolver: &R,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + AsyncValidate<R, ()>,
    R: ?Sized + Sync,
{
    decode_async_with(
        bytes,
        format,
        max_frame_bytes,
        &ValidationContext::default(),
        resolver,
    )
    .await
}

/// Size-check, deserialize, normalize, and run sync + async validation with `ctx`.
pub async fn decode_async_with<T, R>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
    resolver: &R,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + AsyncValidate<R, ()>,
    R: ?Sized + Sync,
{
    let mut value: T = deserialize_framed(bytes, format, max_frame_bytes)?;
    value.normalize();
    value
        .validate_async_with(ctx, resolver)
        .await
        .map_err(Error::from)?;
    Ok(value)
}

/// Size-check, deserialize, normalize, and run sync + async validation in `Scope` with default context.
pub async fn decode_async_in<S, T, R>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
    resolver: &R,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + AsyncValidate<R, S>,
    R: ?Sized + Sync,
{
    decode_async_in_with::<S, T, R>(
        bytes,
        format,
        max_frame_bytes,
        &ValidationContext::default(),
        resolver,
    )
    .await
}

/// Size-check, deserialize, normalize, and run sync + async validation in `Scope` with `ctx`.
pub async fn decode_async_in_with<S, T, R>(
    bytes: &[u8],
    format: Format,
    max_frame_bytes: usize,
    ctx: &ValidationContext,
    resolver: &R,
) -> Result<T, Error>
where
    T: DeserializeOwned + Normalize + AsyncValidate<R, S>,
    R: ?Sized + Sync,
{
    let mut value: T = deserialize_framed(bytes, format, max_frame_bytes)?;
    value.normalize();
    value
        .validate_async_with(ctx, resolver)
        .await
        .map_err(Error::from)?;
    Ok(value)
}

#[cfg(all(test, feature = "json"))]
mod tests {
    use serde::{Deserialize, Serialize};
    use pactum_annotations::Model;

    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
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
            Format::Json,
            512_000,
        )
        .unwrap();
        let note: Note = decode(&bytes, Format::Json, 512_000).unwrap();
        assert_eq!(note.body, "hi");
    }

    #[test]
    fn rejects_empty_body() {
        let err = encode(
            Note { body: "   ".into() },
            Format::Json,
            512_000,
        )
        .unwrap_err();
        assert_eq!(err.code(), "STRING_TOO_SHORT");
    }

    #[test]
    fn context_validation_round_trip() {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
        struct Scheduled {
            #[check(timestamp_ms(after_now))]
            at_ms: i64,
        }

        let ok = encode_with(
            Scheduled { at_ms: 200 },
            Format::Json,
            512_000,
            &ValidationContext::with_now_ms(100),
        )
        .unwrap();
        let err = decode_with::<Scheduled>(
            &ok,
            Format::Json,
            512_000,
            &ValidationContext::with_now_ms(300),
        )
        .unwrap_err();
        assert_eq!(err.code(), "TIMESTAMP_NOT_AFTER_NOW");
    }

    #[test]
    fn bounded_writer_reports_exact_size_and_msgpack_rejects_trailing_bytes() {
        let err = encode(
            Note {
                body: "hello world".into(),
            },
            Format::Json,
            8,
        )
        .unwrap_err();
        match err {
            Error::FrameTooLarge {
                max_frame_bytes,
                actual_bytes,
                ..
            } => {
                assert_eq!(max_frame_bytes, 8);
                assert_eq!(actual_bytes, b"{\"body\":\"hello world\"}".len() as u64);
            }
            other => panic!("expected FrameTooLarge, got {other:?}"),
        }

        #[cfg(feature = "msgpack")]
        {
            let mut mp = encode(
                Note {
                    body: "clean".into(),
                },
                Format::Binary,
                1024,
            )
            .unwrap();
            let ok: Note = decode(&mp, Format::Binary, 1024).unwrap();
            assert_eq!(ok.body, "clean");

            mp.push(0xc0); // trailing nil byte
            let trailing_err = decode::<Note>(&mp, Format::Binary, 1024).unwrap_err();
            assert_eq!(trailing_err.code(), "CODEC");
            assert!(trailing_err.reason().contains("trailing bytes"));
        }
    }
}
