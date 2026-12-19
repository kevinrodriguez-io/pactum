use std::any::TypeId;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};

use axum::body::Bytes;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::header::CONTENT_TYPE;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, head, options, patch, post, put, trace, MethodRouter};
use axum::Router;
use pactum_annotations::{Normalize, Validate};
use pactum_core::{validate_model, Error, Format, Operation};
use serde::Serialize;

use crate::error::PactumError;
use crate::format::{response_format, CONTENT_TYPE_JSON};
use crate::response::{is_bodyless_status, PactumResponse};

/// Failure outcome from a [`PactumHandler`] invocation.
///
/// - [`OpFailure::Pactum`] is encoded in the client's negotiated wire format (`JSON` or `MessagePack`).
/// - [`OpFailure::Raw`] preserves non-`PactumError` extractor rejections (including headers such as
///   `WWW-Authenticate`, `Retry-After`, `Location`, and plain-text diagnostics) verbatim.
#[derive(Debug)]
pub enum OpFailure {
    Pactum(PactumError),
    Raw(Response),
}

/// Return type accepted by handlers bound via [`PactumRouterExt::pactum_route`].
///
/// Implemented for `Op::Response` directly and `Result<Op::Response, E>` where `E: Into<PactumError>`.
pub trait IntoOpResult<T> {
    fn into_op_result(self) -> Result<T, PactumError>;
}

impl<T> IntoOpResult<T> for T {
    fn into_op_result(self) -> Result<T, PactumError> {
        Ok(self)
    }
}

impl<T, E: Into<PactumError>> IntoOpResult<T> for Result<T, E> {
    fn into_op_result(self) -> Result<T, PactumError> {
        self.map_err(Into::into)
    }
}

/// Async handler bound to a compile-time [`Operation`] `Op`.
pub trait PactumHandler<Op, S, Args>: Clone + Send + Sync + 'static
where
    Op: Operation,
{
    type Future: Future<Output = Result<Op::Response, OpFailure>> + Send;

    fn call(self, req: Request, state: S) -> Self::Future;
}

impl<Op, S, F, Fut, R> PactumHandler<Op, S, ()> for F
where
    Op: Operation,
    S: Send + Sync + 'static,
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoOpResult<Op::Response> + 'static,
{
    type Future = Pin<Box<dyn Future<Output = Result<Op::Response, OpFailure>> + Send>>;

    fn call(self, _req: Request, _state: S) -> Self::Future {
        Box::pin(async move { self().await.into_op_result().map_err(OpFailure::Pactum) })
    }
}

macro_rules! impl_pactum_handler {
    (
        [$($ty:ident),*], $last:ident
    ) => {
        #[allow(non_snake_case, unused_mut)]
        impl<Op, S, F, Fut, R, M, $($ty,)* $last> PactumHandler<Op, S, (M, $($ty,)* $last)> for F
        where
            Op: Operation,
            S: Send + Sync + 'static,
            F: FnOnce($($ty,)* $last) -> Fut + Clone + Send + Sync + 'static,
            Fut: Future<Output = R> + Send + 'static,
            R: IntoOpResult<Op::Response> + 'static,
            $(
                $ty: FromRequestParts<S> + Send + 'static,
                $ty::Rejection: IntoResponse + Send + 'static,
            )*
            $last: FromRequest<S, M> + Send + 'static,
            $last::Rejection: IntoResponse + Send + 'static,
        {
            type Future = Pin<Box<dyn Future<Output = Result<Op::Response, OpFailure>> + Send>>;

            fn call(self, req: Request, state: S) -> Self::Future {
                Box::pin(async move {
                    let (mut parts, body) = req.into_parts();
                    $(
                        let $ty = match $ty::from_request_parts(&mut parts, &state).await {
                            Ok(v) => v,
                            Err(rej) => return Err(rejection_to_op_failure(rej)),
                        };
                    )*
                    let req = Request::from_parts(parts, body);
                    let $last = match $last::from_request(req, &state).await {
                        Ok(v) => v,
                        Err(rej) => return Err(rejection_to_op_failure(rej)),
                    };
                    self($($ty,)* $last)
                        .await
                        .into_op_result()
                        .map_err(OpFailure::Pactum)
                })
            }
        }
    };
}

impl_pactum_handler!([], T1);
impl_pactum_handler!([T1], T2);
impl_pactum_handler!([T1, T2], T3);
impl_pactum_handler!([T1, T2, T3], T4);
impl_pactum_handler!([T1, T2, T3, T4], T5);
impl_pactum_handler!([T1, T2, T3, T4, T5], T6);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6], T7);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7], T8);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8], T9);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9], T10);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10], T11);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11], T12);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12], T13);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13], T14);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14], T15);
impl_pactum_handler!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15], T16);

fn rejection_to_op_failure<E: IntoResponse + 'static>(rej: E) -> OpFailure {
    let mut slot = Some(rej);
    let any_slot: &mut dyn std::any::Any = &mut slot;
    if let Some(pe) = any_slot.downcast_mut::<Option<PactumError>>() {
        if let Some(err) = pe.take() {
            return OpFailure::Pactum(err);
        }
    }
    OpFailure::Raw(slot.expect("rejection slot still present").into_response())
}

fn encode_op_response<Op>(
    result: Result<Op::Response, OpFailure>,
    format: Format,
    max_frame_bytes: usize,
) -> Response
where
    Op: Operation,
    Op::Response: Serialize + Normalize + Validate + 'static,
{
    match result {
        Ok(value) => {
            let status = StatusCode::from_u16(Op::ROUTE.status).unwrap_or(StatusCode::OK);
            if is_bodyless_status(status) || TypeId::of::<Op::Response>() == TypeId::of::<()>() {
                match validate_model(value) {
                    Ok(_) => status.into_response(),
                    Err(_) => PactumError::internal("response encoding failed")
                        .with_format(format)
                        .into_response(),
                }
            } else {
                PactumResponse::with_status(status, value)
                    .with_format(format)
                    .with_max_frame_bytes(max_frame_bytes)
                    .into_response()
            }
        }
        Err(OpFailure::Pactum(err)) => err.with_format(format).into_response(),
        Err(OpFailure::Raw(resp)) => resp,
    }
}

fn bind_method<S, F, Fut>(method: &str, f: F) -> MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
    F: FnOnce(axum::extract::State<S>, Request) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Response> + Send + 'static,
{
    match method.to_ascii_uppercase().as_str() {
        "GET" => get(f),
        "POST" => post(f),
        "PUT" => put(f),
        "PATCH" => patch(f),
        "DELETE" => delete(f),
        "HEAD" => head(f),
        "OPTIONS" => options(f),
        "TRACE" => trace(f),
        other => panic!("unsupported HTTP method `{other}` in pactum::Operation::ROUTE"),
    }
}

/// Extension trait on [`axum::Router`] for compile-time typed Pactum operation routing.
pub trait PactumRouterExt<S>
where
    S: Clone + Send + Sync + 'static,
{
    /// Register an Axum handler against a compile-time Pactum [`Operation`] `Op`.
    ///
    /// Automatically binds `Op::ROUTE.path` and `Op::ROUTE.method`, negotiates JSON/MessagePack
    /// response encoding, enforces `Op::Response` at compile time, and replies with `Op::ROUTE.status`.
    fn pactum_route<Op, H, Args>(self, handler: H) -> Self
    where
        Op: Operation + 'static,
        Op::Response: Serialize + Normalize + Validate + Send + 'static,
        H: PactumHandler<Op, S, Args>;

    /// Register an Axum handler against [`Operation`] `Op` with an explicit response frame size limit.
    fn pactum_route_with_max_frame_bytes<Op, H, Args>(
        self,
        max_frame_bytes: usize,
        handler: H,
    ) -> Self
    where
        Op: Operation + 'static,
        Op::Response: Serialize + Normalize + Validate + Send + 'static,
        H: PactumHandler<Op, S, Args>;

    /// Mount a cached `GET` OpenAPI 3.1 JSON endpoint powered by `contract_openapi_json`.
    fn pactum_openapi(self, path: &str, render: fn() -> Result<String, Error>) -> Self;
}

impl<S> PactumRouterExt<S> for Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn pactum_route<Op, H, Args>(self, handler: H) -> Self
    where
        Op: Operation + 'static,
        Op::Response: Serialize + Normalize + Validate + Send + 'static,
        H: PactumHandler<Op, S, Args>,
    {
        self.pactum_route_with_max_frame_bytes::<Op, H, Args>(Op::MAX_FRAME_BYTES, handler)
    }

    fn pactum_route_with_max_frame_bytes<Op, H, Args>(
        self,
        max_frame_bytes: usize,
        handler: H,
    ) -> Self
    where
        Op: Operation + 'static,
        Op::Response: Serialize + Normalize + Validate + Send + 'static,
        H: PactumHandler<Op, S, Args>,
    {
        let method_router = bind_method(
            Op::ROUTE.method,
            move |axum::extract::State(state): axum::extract::State<S>, req: Request| async move {
                let resp_fmt = response_format(req.headers());
                let res = handler.call(req, state).await;
                encode_op_response::<Op>(res, resp_fmt, max_frame_bytes)
            },
        );
        self.route(Op::ROUTE.path, method_router)
    }

    fn pactum_openapi(self, path: &str, render: fn() -> Result<String, Error>) -> Self {
        let cache: Arc<OnceLock<Result<Bytes, ()>>> = Arc::new(OnceLock::new());
        self.route(
            path,
            get(move || {
                let cache = Arc::clone(&cache);
                async move {
                    match cache.get_or_init(|| render().map(Bytes::from).map_err(|_| ())) {
                        Ok(spec) => (
                            StatusCode::OK,
                            [(CONTENT_TYPE, CONTENT_TYPE_JSON)],
                            spec.clone(),
                        )
                            .into_response(),
                        Err(()) => PactumError::internal("failed to render OpenAPI specification")
                            .into_response(),
                    }
                }
            }),
        )
    }
}
