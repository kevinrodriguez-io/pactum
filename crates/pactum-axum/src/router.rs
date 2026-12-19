use std::any::TypeId;
use std::future::Future;
use std::pin::Pin;

use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::header::CONTENT_TYPE;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, head, options, patch, post, put, trace, MethodRouter};
use axum::Router;
use pactum_annotations::{Normalize, Validate};
use pactum_core::{Error, Format, Operation};
use serde::Serialize;

use crate::error::PactumError;
use crate::format::{response_format, CONTENT_TYPE_JSON};
use crate::response::PactumResponse;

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
    type Future: Future<Output = Result<Op::Response, PactumError>> + Send;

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
    type Future = Pin<Box<dyn Future<Output = Result<Op::Response, PactumError>> + Send>>;

    fn call(self, _req: Request, _state: S) -> Self::Future {
        Box::pin(async move { self().await.into_op_result() })
    }
}

impl<Op, S, F, Fut, R, M, T1> PactumHandler<Op, S, (M, T1)> for F
where
    Op: Operation,
    S: Send + Sync + 'static,
    F: FnOnce(T1) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoOpResult<Op::Response> + 'static,
    T1: FromRequest<S, M> + Send + 'static,
    T1::Rejection: IntoResponse + Send + 'static,
{
    type Future = Pin<Box<dyn Future<Output = Result<Op::Response, PactumError>> + Send>>;

    fn call(self, req: Request, state: S) -> Self::Future {
        Box::pin(async move {
            let t1 = match T1::from_request(req, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            self(t1).await.into_op_result()
        })
    }
}

impl<Op, S, F, Fut, R, M, T1, T2> PactumHandler<Op, S, (M, T1, T2)> for F
where
    Op: Operation,
    S: Send + Sync + 'static,
    F: FnOnce(T1, T2) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoOpResult<Op::Response> + 'static,
    T1: FromRequestParts<S> + Send + 'static,
    T1::Rejection: IntoResponse + Send,
    T2: FromRequest<S, M> + Send + 'static,
    T2::Rejection: IntoResponse + Send + 'static,
{
    type Future = Pin<Box<dyn Future<Output = Result<Op::Response, PactumError>> + Send>>;

    fn call(self, req: Request, state: S) -> Self::Future {
        Box::pin(async move {
            let (mut parts, body) = req.into_parts();
            let t1 = match T1::from_request_parts(&mut parts, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            let req = Request::from_parts(parts, body);
            let t2 = match T2::from_request(req, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            self(t1, t2).await.into_op_result()
        })
    }
}

impl<Op, S, F, Fut, R, M, T1, T2, T3> PactumHandler<Op, S, (M, T1, T2, T3)> for F
where
    Op: Operation,
    S: Send + Sync + 'static,
    F: FnOnce(T1, T2, T3) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoOpResult<Op::Response> + 'static,
    T1: FromRequestParts<S> + Send + 'static,
    T1::Rejection: IntoResponse + Send,
    T2: FromRequestParts<S> + Send + 'static,
    T2::Rejection: IntoResponse + Send,
    T3: FromRequest<S, M> + Send + 'static,
    T3::Rejection: IntoResponse + Send + 'static,
{
    type Future = Pin<Box<dyn Future<Output = Result<Op::Response, PactumError>> + Send>>;

    fn call(self, req: Request, state: S) -> Self::Future {
        Box::pin(async move {
            let (mut parts, body) = req.into_parts();
            let t1 = match T1::from_request_parts(&mut parts, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            let t2 = match T2::from_request_parts(&mut parts, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            let req = Request::from_parts(parts, body);
            let t3 = match T3::from_request(req, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            self(t1, t2, t3).await.into_op_result()
        })
    }
}

impl<Op, S, F, Fut, R, M, T1, T2, T3, T4> PactumHandler<Op, S, (M, T1, T2, T3, T4)> for F
where
    Op: Operation,
    S: Send + Sync + 'static,
    F: FnOnce(T1, T2, T3, T4) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoOpResult<Op::Response> + 'static,
    T1: FromRequestParts<S> + Send + 'static,
    T1::Rejection: IntoResponse + Send,
    T2: FromRequestParts<S> + Send + 'static,
    T2::Rejection: IntoResponse + Send,
    T3: FromRequestParts<S> + Send + 'static,
    T3::Rejection: IntoResponse + Send,
    T4: FromRequest<S, M> + Send + 'static,
    T4::Rejection: IntoResponse + Send + 'static,
{
    type Future = Pin<Box<dyn Future<Output = Result<Op::Response, PactumError>> + Send>>;

    fn call(self, req: Request, state: S) -> Self::Future {
        Box::pin(async move {
            let (mut parts, body) = req.into_parts();
            let t1 = match T1::from_request_parts(&mut parts, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            let t2 = match T2::from_request_parts(&mut parts, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            let t3 = match T3::from_request_parts(&mut parts, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            let req = Request::from_parts(parts, body);
            let t4 = match T4::from_request(req, &state).await {
                Ok(v) => v,
                Err(rej) => return Err(rejection_to_pactum_error(rej)),
            };
            self(t1, t2, t3, t4).await.into_op_result()
        })
    }
}

fn rejection_to_pactum_error<E: IntoResponse + 'static>(rej: E) -> PactumError {
    let mut slot = Some(rej);
    let any_slot: &mut dyn std::any::Any = &mut slot;
    if let Some(pe) = any_slot.downcast_mut::<Option<PactumError>>() {
        if let Some(err) = pe.take() {
            return err;
        }
    }
    let resp = slot
        .expect("rejection slot still present")
        .into_response();
    let status = resp.status();
    PactumError::with_status(
        status,
        format!("HTTP_{}", status.as_u16()),
        status
            .canonical_reason()
            .unwrap_or("request extraction failed"),
    )
}

fn encode_op_response<Op>(result: Result<Op::Response, PactumError>, format: Format) -> Response
where
    Op: Operation,
    Op::Response: Serialize + Normalize + Validate + 'static,
{
    match result {
        Ok(value) => {
            let status = StatusCode::from_u16(Op::ROUTE.status).unwrap_or(StatusCode::OK);
            if TypeId::of::<Op::Response>() == TypeId::of::<()>() {
                status.into_response()
            } else {
                PactumResponse::with_status(status, value)
                    .with_format(format)
                    .with_max_frame_bytes(Op::MAX_FRAME_BYTES)
                    .into_response()
            }
        }
        Err(err) => err.with_format(format).into_response(),
    }
}

fn bind_method<S, F, Fut>(method: &str, f: F) -> MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
    F: FnOnce(axum::extract::State<S>, Request) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Response> + Send + 'static,
{
    match method {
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

    /// Mount a `GET` OpenAPI 3.1 JSON endpoint powered by `contract_openapi_json`.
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
        let method_router = bind_method(
            Op::ROUTE.method,
            move |axum::extract::State(state): axum::extract::State<S>, req: Request| async move {
                let resp_fmt = response_format(req.headers());
                let res = handler.call(req, state).await;
                encode_op_response::<Op>(res, resp_fmt)
            },
        );
        self.route(Op::ROUTE.path, method_router)
    }

    fn pactum_openapi(self, path: &str, render: fn() -> Result<String, Error>) -> Self {
        self.route(
            path,
            get(move || async move {
                match render() {
                    Ok(spec) => (StatusCode::OK, [(CONTENT_TYPE, CONTENT_TYPE_JSON)], spec)
                        .into_response(),
                    Err(err) => PactumError::internal(err.to_string()).into_response(),
                }
            }),
        )
    }
}
