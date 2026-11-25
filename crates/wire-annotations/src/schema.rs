use serde::{Deserialize, Serialize};

/// Static description of a model for the contract catalog and IDL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSchema {
    pub name: String,
    pub kind: ModelKind,
    pub fields: Vec<FieldSchema>,
    pub invariants: Vec<InvariantSpec>,
    /// For command enums: one entry per variant.
    pub commands: Vec<CommandSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModelKind {
    Struct,
    Enum,
    CommandEnum,
}

/// One field on a struct or enum variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSchema {
    pub name: String,
    pub type_name: String,
    pub optional: bool,
    pub normalizers: Vec<String>,
    pub invariants: Vec<InvariantSpec>,
}

/// One check or constraint the host may discover. Enforcement still runs in Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantSpec {
    pub code: String,
    pub field: Option<String>,
    pub kind: String,
    pub detail: String,
}

/// Discoverable command: name, reply type, fields, and invariants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    /// Wire / catalog name (`sendSomeEmoji`).
    pub name: String,
    /// Rust reply type name (`EmojiAck`).
    pub reply: String,
    pub fields: Vec<FieldSchema>,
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
            fields,
            invariants,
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
            fields: Vec::new(),
            invariants,
            commands,
        }
    }
}
