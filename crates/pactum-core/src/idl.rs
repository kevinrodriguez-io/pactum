use crate::catalog::ContractCatalog;
use crate::error::Error;

/// Render `pactum.idl.json` from a catalog. Same data a host reads via `*_catalog()`.
pub fn render_idl_json(catalog: &ContractCatalog) -> Result<String, Error> {
    serde_json::to_string_pretty(catalog).map_err(|err| Error::Codec {
        reason: err.to_string(),
    })
}
