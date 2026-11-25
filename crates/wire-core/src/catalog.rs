use serde::{Deserialize, Serialize};
use wire_annotations::{CommandSpec, ModelSchema};

/// Whole-contract discovery surface a host framework can walk at startup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractCatalog {
    pub name: String,
    pub version: String,
    pub commands: Vec<CommandSpec>,
    pub operations: Vec<OperationSpec>,
    pub events: Vec<String>,
    pub models: Vec<ModelSchema>,
}

/// HTTP-style operation: body type in, response type out. Path stays on the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationSpec {
    pub name: String,
    pub body: String,
    pub response: String,
}

impl ContractCatalog {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            commands: Vec::new(),
            operations: Vec::new(),
            events: Vec::new(),
            models: Vec::new(),
        }
    }

    pub fn with_commands(mut self, commands: Vec<CommandSpec>) -> Self {
        self.commands = commands;
        self
    }

    pub fn with_operations(mut self, operations: Vec<OperationSpec>) -> Self {
        self.operations = operations;
        self
    }

    pub fn with_events(mut self, events: Vec<String>) -> Self {
        self.events = events;
        self
    }

    pub fn with_models(mut self, models: Vec<ModelSchema>) -> Self {
        self.models = models;
        self
    }
}
