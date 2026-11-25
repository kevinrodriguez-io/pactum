use crate::catalog::ContractCatalog;
use crate::error::WireError;

/// Render `wire.idl.json` from a catalog. Same data a host reads via `*_catalog()`.
pub fn render_idl_json(catalog: &ContractCatalog) -> Result<String, WireError> {
    serde_json::to_string_pretty(catalog).map_err(|err| WireError::Codec {
        reason: err.to_string(),
    })
}
