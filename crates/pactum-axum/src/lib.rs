//! Opt-in Axum 0.8 host adapter for [`pactum`](https://docs.rs/pactum) contracts.
//!
//! Keep `*-contract` and `*-logic` crates 100% IO-free and framework-free; add `pactum-axum` only
//! to your Axum backend host crate.
//!
//! # Compile-time Operation Safety
//!
//! Binding a handler with [`PactumRouterExt::pactum_route`] enforces `Op::ROUTE` (`method`, `path`,
//! `status`) and `Op::Response` at compile time. Even when an operation's PascalCase name matches
//! a model name (`health() -> Health`), `ops::Health` never shadows the model:
//!
//! ```no_run
//! use axum::Router;
//! use pactum::{contract, export, Model};
//! use pactum_axum::{PactumError, PactumRouterExt};
//! use serde::{Deserialize, Serialize};
//!
//! #[export]
//! #[derive(Debug, Clone, Serialize, Deserialize, Model)]
//! pub struct Health { pub ok: bool }
//!
//! contract! {
//!     name: "demo",
//!     operations: [
//!         health() -> Health @ GET "/health" = 200,
//!     ],
//!     models: [Health],
//! }
//!
//! async fn health_handler() -> Result<Health, PactumError> {
//!     Ok(Health { ok: true })
//! }
//!
//! fn main() {
//!     let _router: Router = Router::new()
//!         .pactum_route::<ops::Health, _, _>(health_handler);
//! }
//! ```
//!
//! Returning the wrong model fails to compile (`E0277`):
//!
//! ```compile_fail,E0277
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
//! fn main() {
//!     let _router: Router = Router::new()
//!         .pactum_route::<ops::GetItem, _, _>(wrong_handler);
//! }
//! ```
//!
//! Reading a body field on a bodyless operation via [`OpInput`] also fails to compile (`E0609`):
//!
//! ```compile_fail,E0609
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
//!
//! fn main() {}
//! ```

#[cfg(not(any(feature = "json", feature = "msgpack")))]
compile_error!("pactum-axum requires at least one of the `json` or `msgpack` features");

pub mod error;
pub mod extract;
pub mod format;
pub mod response;
pub mod router;

pub use error::PactumError;
pub use extract::{
    OpInput, OpInputAsync, OpInputScoped, Pactum, PactumAsync, PactumHeaders, PactumPath,
    PactumQuery, PactumScoped,
};
pub use format::{
    content_type_for, parse_request_content_type, request_format, response_format,
    NegotiatedFormat, CONTENT_TYPE_JSON, CONTENT_TYPE_MSGPACK,
};
pub use response::PactumResponse;
pub use router::{IntoOpResult, OpFailure, PactumHandler, PactumRouterExt};
