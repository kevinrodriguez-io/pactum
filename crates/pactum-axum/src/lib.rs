//! Opt-in Axum 0.8 host adapter for [`pactum`](https://docs.rs/pactum) contracts.
//!
//! Keep `*-contract` and `*-logic` crates 100% IO-free and framework-free; add `pactum-axum` only
//! to your Axum backend host crate.
//!
//! # Compile-time Operation Safety
//!
//! Binding a handler with [`PactumRouterExt::pactum_route`] enforces `Op::ROUTE` (`method`, `path`,
//! `status`) and `Op::Response` at compile time. Returning the wrong model fails to compile:
//!
//! ```compile_fail
//! use axum::Router;
//! use pactum::{contract, export, Model};
//! use pactum_axum::{PactumError, PactumRouterExt};
//! use serde::{Deserialize, Serialize};
//!
//! #[export]
//! #[derive(Debug, Clone, Serialize, Deserialize, Model)]
//! pub struct ItemView { pub id: i64 }
//!
//! #[export]
//! #[derive(Debug, Clone, Serialize, Deserialize, Model)]
//! pub struct OtherView { pub ok: bool }
//!
//! contract! {
//!     name: "demo",
//!     operations: [
//!         get_item() -> ItemView @ GET "/items" = 200,
//!     ],
//!     models: [ItemView, OtherView],
//! }
//!
//! async fn wrong_handler() -> Result<OtherView, PactumError> {
//!     Ok(OtherView { ok: true })
//! }
//!
//! let _router: Router = Router::new()
//!     .pactum_route::<ops::GetItem, _, _>(wrong_handler);
//! ```
//!
//! Reading a body field on a bodyless operation via [`OpInput`] also fails to compile:
//!
//! ```compile_fail
//! use pactum::{contract, export, Model};
//! use pactum_axum::{OpInput, PactumError};
//! use serde::{Deserialize, Serialize};
//!
//! #[export]
//! #[derive(Debug, Clone, Serialize, Deserialize, Model)]
//! pub struct OkView { pub ok: bool }
//!
//! contract! {
//!     name: "demo",
//!     operations: [
//!         health() -> OkView @ GET "/health" = 200,
//!     ],
//!     models: [OkView],
//! }
//!
//! async fn bad_body(input: OpInput<ops::Health>) -> Result<OkView, PactumError> {
//!     let _ = input.body.nonexistent_field;
//!     Ok(OkView { ok: true })
//! }
//! ```

pub mod error;
pub mod extract;
pub mod format;
pub mod response;
pub mod router;

pub use error::PactumError;
pub use extract::{
    OpInput, Pactum, PactumAsync, PactumHeaders, PactumPath, PactumQuery, PactumScoped,
};
pub use format::{
    content_type_for, request_format, response_format, NegotiatedFormat, CONTENT_TYPE_JSON,
    CONTENT_TYPE_MSGPACK,
};
pub use response::PactumResponse;
pub use router::{IntoOpResult, PactumHandler, PactumRouterExt};
