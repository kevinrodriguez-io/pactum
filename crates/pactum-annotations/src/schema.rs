use serde::{Deserialize, Serialize};

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(value: &bool) -> bool {
    !*value
}

/// Static description of a model for the contract catalog and IDL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSchema {
    pub name: String,
    pub kind: ModelKind,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub untagged: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ts_type: Option<String>,
    /// Rust `///` documentation attached to the model.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub doc: Option<String>,
    /// `#[deprecated]` or `#[pactum(deprecated)]` marker.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default)]
    pub fields: Vec<FieldSchema>,
    #[serde(default)]
    pub invariants: Vec<InvariantSpec>,
    /// For non-command enums: variant names and fields.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub variants: Vec<VariantSchema>,
    /// For command enums: one entry per variant.
    #[serde(default)]
    pub commands: Vec<CommandSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModelKind {
    Struct,
    Enum,
    CommandEnum,
    /// Single-field tuple struct (`struct UserId(String)`).
    Newtype,
}

/// One field on a struct or enum variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSchema {
    pub name: String,
    pub type_name: String,
    #[serde(default)]
    pub optional: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ts_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub doc: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    /// `#[serde(flatten)]` field.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flatten: bool,
    #[serde(default)]
    pub normalizers: Vec<String>,
    #[serde(default)]
    pub invariants: Vec<InvariantSpec>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub items: Option<Box<FieldSchema>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub map_keys: Option<Box<FieldSchema>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub map_values: Option<Box<FieldSchema>>,
}

/// One variant on a non-command enum (events, server frames, replies).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantSchema {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub doc: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default)]
    pub fields: Vec<FieldSchema>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub tuple: bool,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub invariants: Vec<InvariantSpec>,
}

/// One check or constraint the host may discover. Enforcement still runs in Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantSpec {
    pub code: String,
    #[serde(default)]
    pub field: Option<String>,
    pub kind: String,
    #[serde(default)]
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub scope: Option<String>,
}

/// Discoverable command: name, reply type, fields, and invariants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    /// Wire / catalog name (`sendSomeEmoji`).
    pub name: String,
    /// Rust reply type name (`EmojiAck`).
    pub reply: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub doc: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default)]
    pub fields: Vec<FieldSchema>,
    #[serde(default)]
    pub invariants: Vec<InvariantSpec>,
}

impl ModelSchema {
    pub fn struct_model(name: impl Into<String>, fields: Vec<FieldSchema>) -> Self {
        let invariants = fields
            .iter()
            .flat_map(|f| f.invariants.iter().cloned())
            .collect();
        Self {
            name: name.into(),
            kind: ModelKind::Struct,
            tag: None,
            content: None,
            untagged: false,
            ts_type: None,
            doc: None,
            deprecated: false,
            fields,
            invariants,
            variants: Vec::new(),
            commands: Vec::new(),
        }
    }

    pub fn command_enum(name: impl Into<String>, commands: Vec<CommandSpec>) -> Self {
        let invariants = commands
            .iter()
            .flat_map(|c| c.invariants.iter().cloned())
            .collect();
        Self {
            name: name.into(),
            kind: ModelKind::CommandEnum,
            tag: None,
            content: None,
            untagged: false,
            ts_type: None,
            doc: None,
            deprecated: false,
            fields: Vec::new(),
            invariants,
            variants: Vec::new(),
            commands,
        }
    }
}
