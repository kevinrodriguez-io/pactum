use serde::{Deserialize, Serialize};
use pactum_annotations::{
    string_len, trim, AsyncValidate, AsyncValidationError, DescribeModel, FieldIssue, FieldSchema,
    InvariantSpec, LengthUnit, ModelKind, ModelSchema, Normalize, ScopedValidate, Validate,
    ValidationContext,
};

use crate::error::Error;

/// Opt-in client envelope carrying a correlation `id` alongside a command payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientEnvelope<C> {
    pub id: String,
    pub command: C,
}

impl<C: Normalize> Normalize for ClientEnvelope<C> {
    fn normalize(&mut self) {
        trim(&mut self.id);
        self.command.normalize();
    }
}

impl<C: Validate> Validate for ClientEnvelope<C> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldIssue>> {
        let mut issues = Vec::new();
        if let Err(v) = string_len("id", &self.id, Some(1), Some(128), LengthUnit::Chars) {
            issues.push(v);
        }
        if let Err(inner) = self.command.validate_with(ctx) {
            issues.extend(inner);
        }
        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues)
        }
    }
}

impl<C: ScopedValidate<S>, S> ScopedValidate<S> for ClientEnvelope<C> {
    fn validate_scoped_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldIssue>> {
        let mut issues = Vec::new();
        if let Err(v) = string_len("id", &self.id, Some(1), Some(128), LengthUnit::Chars) {
            issues.push(v);
        }
        if let Err(inner) = self.command.validate_scoped_with(ctx) {
            issues.extend(inner);
        }
        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues)
        }
    }
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    pactum_annotations::__async_trait::async_trait
)]
#[cfg_attr(
    target_arch = "wasm32",
    pactum_annotations::__async_trait::async_trait(?Send)
)]
impl<C, Res, S> AsyncValidate<Res, S> for ClientEnvelope<C>
where
    C: ScopedValidate<S> + AsyncValidate<Res, S> + Sync,
    Res: ?Sized + Sync,
    S: 'static,
{
    async fn validate_async_with(
        &self,
        ctx: &ValidationContext,
        resolver: &Res,
    ) -> Result<(), AsyncValidationError> {
        if let Err(id_issue) = string_len("id", &self.id, Some(1), Some(128), LengthUnit::Chars) {
            let mut issues = vec![id_issue];
            if let Err(inner) = self.command.validate_scoped_with(ctx) {
                issues.extend(inner);
            }
            return Err(AsyncValidationError::Issues(issues));
        }
        self.command.validate_async_with(ctx, resolver).await
    }
}

impl<C: DescribeModel> DescribeModel for ClientEnvelope<C> {
    fn model_schema() -> ModelSchema {
        let cmd_schema = C::model_schema();
        ModelSchema {
            name: format!("ClientEnvelope<{}>", cmd_schema.name),
            kind: ModelKind::Struct,
            tag: None,
            content: None,
            untagged: false,
            ts_type: None,
            doc: None,
            deprecated: false,
            fields: vec![
                FieldSchema {
                    name: "id".to_string(),
                    type_name: "String".to_string(),
                    optional: false,
                    ts_type: None,
                    doc: None,
                    deprecated: false,
                    flatten: false,
                    normalizers: vec!["trim".to_string()],
                    invariants: vec![
                        InvariantSpec {
                            code: "STRING_TOO_SHORT".to_string(),
                            field: Some("id".to_string()),
                            kind: "string_min".to_string(),
                            detail: "min=1;unit=chars".to_string(),
                            scope: None,
                        },
                        InvariantSpec {
                            code: "STRING_TOO_LONG".to_string(),
                            field: Some("id".to_string()),
                            kind: "string_max".to_string(),
                            detail: "max=128;unit=chars".to_string(),
                            scope: None,
                        },
                    ],
                    items: None,
                    map_keys: None,
                    map_values: None,
                },
                FieldSchema {
                    name: "command".to_string(),
                    type_name: cmd_schema.name,
                    optional: false,
                    ts_type: None,
                    doc: None,
                    deprecated: false,
                    flatten: false,
                    normalizers: Vec::new(),
                    invariants: Vec::new(),
                    items: None,
                    map_keys: None,
                    map_values: None,
                },
            ],
            invariants: Vec::new(),
            variants: Vec::new(),
            commands: Vec::new(),
        }
    }
}

/// Opt-in server envelope carrying correlated replies, server-pushed events, or structured errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "frame", rename_all = "camelCase")]
pub enum ServerEnvelope<R, E> {
    Reply { id: String, reply: R },
    Event { event: E },
    Error {
        #[serde(skip_serializing_if = "Option::is_none", default)]
        id: Option<String>,
        code: String,
        reason: String,
        #[serde(default)]
        issues: Vec<FieldIssue>,
    },
}

impl<R, E> ServerEnvelope<R, E> {
    #[must_use]
    pub fn from_pactum_error(id: Option<String>, err: &Error) -> Self {
        Self::Error {
            id,
            code: err.code().to_string(),
            reason: err.reason().to_string(),
            issues: err.issues().to_vec(),
        }
    }
}

impl<R: Normalize, E: Normalize> Normalize for ServerEnvelope<R, E> {
    fn normalize(&mut self) {
        match self {
            Self::Reply { id, reply } => {
                trim(id);
                reply.normalize();
            }
            Self::Event { event } => event.normalize(),
            Self::Error { id: Some(id), .. } => trim(id),
            Self::Error { id: None, .. } => {}
        }
    }
}

impl<R: Validate, E: Validate> Validate for ServerEnvelope<R, E> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldIssue>> {
        match self {
            Self::Reply { id, reply } => {
                let mut issues = Vec::new();
                if let Err(v) = string_len("id", id, Some(1), Some(128), LengthUnit::Chars) {
                    issues.push(v);
                }
                if let Err(inner) = reply.validate_with(ctx) {
                    issues.extend(inner);
                }
                if issues.is_empty() {
                    Ok(())
                } else {
                    Err(issues)
                }
            }
            Self::Event { event } => event.validate_with(ctx),
            Self::Error { .. } => Ok(()),
        }
    }
}

impl<R: ScopedValidate<S>, E: ScopedValidate<S>, S> ScopedValidate<S> for ServerEnvelope<R, E> {
    fn validate_scoped_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldIssue>> {
        match self {
            Self::Reply { id, reply } => {
                let mut issues = Vec::new();
                if let Err(v) = string_len("id", id, Some(1), Some(128), LengthUnit::Chars) {
                    issues.push(v);
                }
                if let Err(inner) = reply.validate_scoped_with(ctx) {
                    issues.extend(inner);
                }
                if issues.is_empty() {
                    Ok(())
                } else {
                    Err(issues)
                }
            }
            Self::Event { event } => event.validate_scoped_with(ctx),
            Self::Error { .. } => Ok(()),
        }
    }
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    pactum_annotations::__async_trait::async_trait
)]
#[cfg_attr(
    target_arch = "wasm32",
    pactum_annotations::__async_trait::async_trait(?Send)
)]
impl<R, E, Res, S> AsyncValidate<Res, S> for ServerEnvelope<R, E>
where
    R: ScopedValidate<S> + AsyncValidate<Res, S> + Sync,
    E: AsyncValidate<Res, S> + Sync,
    Res: ?Sized + Sync,
    S: 'static,
{
    async fn validate_async_with(
        &self,
        ctx: &ValidationContext,
        resolver: &Res,
    ) -> Result<(), AsyncValidationError> {
        match self {
            Self::Reply { id, reply } => {
                if let Err(id_issue) = string_len("id", id, Some(1), Some(128), LengthUnit::Chars) {
                    let mut issues = vec![id_issue];
                    if let Err(inner) = reply.validate_scoped_with(ctx) {
                        issues.extend(inner);
                    }
                    return Err(AsyncValidationError::Issues(issues));
                }
                reply.validate_async_with(ctx, resolver).await
            }
            Self::Event { event } => event.validate_async_with(ctx, resolver).await,
            Self::Error { .. } => Ok(()),
        }
    }
}

#[cfg(all(test, feature = "json"))]
mod tests {
    use serde::{Deserialize, Serialize};
    use pactum_annotations::Model;

    use super::*;
    use crate::codec::{decode, encode, Format};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
    #[serde(tag = "command", rename_all = "camelCase")]
    enum Cmd {
        Ping {
            #[norm(trim)]
            #[check(string(min = 1))]
            msg: String,
        },
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
    struct Pong {
        ok: bool,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
    #[serde(tag = "type", rename_all = "camelCase")]
    enum Ev {
        Tick { seq: i64 },
    }

    #[test]
    fn correlated_envelope_roundtrip_and_error() {
        let req = ClientEnvelope {
            id: " req-1 ".to_string(),
            command: Cmd::Ping {
                msg: "  hi ".into(),
            },
        };
        let bytes = encode(req, Format::Json, 64_000).unwrap();
        let decoded: ClientEnvelope<Cmd> = decode(&bytes, Format::Json, 64_000).unwrap();
        assert_eq!(decoded.id, "req-1");
        assert_eq!(
            decoded.command,
            Cmd::Ping {
                msg: "hi".into()
            }
        );

        let err = decode::<ClientEnvelope<Cmd>>(br#"{"id":"req-2","command":{"command":"ping","msg":" "}}"#, Format::Json, 64_000).unwrap_err();
        let frame: ServerEnvelope<Pong, Ev> = ServerEnvelope::from_pactum_error(Some("req-2".into()), &err);
        let out = encode(frame, Format::Json, 64_000).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("\"frame\":\"error\""));
        assert!(text.contains("STRING_TOO_SHORT"));
    }
}
