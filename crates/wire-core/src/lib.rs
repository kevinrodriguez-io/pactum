//! Wire codecs, errors, and contract catalog primitives.

pub mod catalog;
pub mod codec;
pub mod error;
pub mod idl;
pub mod peek;
pub mod ts;

pub use catalog::{ContractCatalog, OperationSpec};
pub use codec::{decode, encode, WireFormat};
pub use error::WireError;
pub use idl::render_idl_json;
pub use peek::peek_string_field;
pub use ts::render_typescript;
