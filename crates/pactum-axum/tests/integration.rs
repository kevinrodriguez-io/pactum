#![allow(unexpected_cfgs)]

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::extract::State;
use axum::http::header::{ACCEPT, CONTENT_TYPE};
use axum::http::{Request, StatusCode};
use axum::routing::post;
use axum::Router;
use pactum::{contract, decode, encode, export, Error, Format, Model, Server};
use pactum_axum::{
    OpInput, Pactum, PactumAsync, PactumError, PactumResponse, PactumRouterExt, PactumScoped,
    CONTENT_TYPE_JSON, CONTENT_TYPE_MSGPACK,
};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

#[export]
pub trait EmailStore {
    async fn email_available(&self, email: &str) -> Result<bool, Error>;
}

#[export(scope(server, resolver = EmailStore))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountBody {
    #[norm(trim, lowercase)]
    #[check(
        email,
        resolve(
            server::email_available,
            code = "EMAIL_TAKEN",
            reason = "email is already registered"
        )
    )]
    pub email: String,
    #[norm(trim)]
    #[check(string(min = 2, max = 32), server(string(min = 3)))]
    pub display_name: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct AccountParams {
    #[norm(trim, lowercase)]
    #[check(slug)]
    pub slug: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct AccountQuery {
    #[check(number(min = 1, max = 50))]
    pub limit: u32,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct AuthHeaders {
    #[serde(rename = "X-Api-Key")]
    #[norm(trim)]
    #[check(string(min = 6))]
    pub api_key: String,
    #[serde(rename = "X-Retry-Count", default)]
    pub retry_count: Option<u32>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub slug: String,
    pub email: String,
    pub limit: u32,
    pub key_len: usize,
}

contract! {
    name: "accounts",
    operations: [
        create_account(CreateAccountBody) -> AccountView
            @ POST "/api/accounts/{slug}" = 201
            params AccountParams
            query AccountQuery
            headers AuthHeaders
            errors [409],
        delete_account() -> ()
            @ DELETE "/api/accounts/{slug}" = 204
            params AccountParams,
    ],
    models: [CreateAccountBody, AccountParams, AccountQuery, AuthHeaders, AccountView],
}

#[derive(Clone)]
struct TestStore {
    taken: Arc<Vec<String>>,
    fail_host: bool,
}

#[pactum::async_trait]
impl EmailStore for TestStore {
    async fn email_available(&self, email: &str) -> Result<bool, Error> {
        if self.fail_host {
            return Err(Error::host("DB_DOWN", "database unreachable"));
        }
        Ok(!self.taken.iter().any(|e| e == email))
    }
}

async fn create_account_handler(
    OpInput {
        body,
        params,
        query,
        headers,
        ..
    }: OpInput<ops::CreateAccount>,
) -> Result<AccountView, PactumError> {
    Ok(AccountView {
        slug: params.slug,
        email: body.email,
        limit: query.limit,
        key_len: headers.api_key.len() + headers.retry_count.unwrap_or(0) as usize,
    })
}

async fn delete_account_handler(
    OpInput { params, .. }: OpInput<ops::DeleteAccount>,
) -> Result<(), PactumError> {
    if params.slug == "missing" {
        return Err(PactumError::not_found("account not found"));
    }
    Ok(())
}

#[tokio::test]
async fn typed_route_handles_json_msgpack_params_query_headers_and_204() {
    let app = Router::new()
        .pactum_route::<ops::CreateAccount, _, _>(create_account_handler)
        .pactum_route::<ops::DeleteAccount, _, _>(delete_account_handler)
        .pactum_openapi("/openapi.json", contract_openapi_json);

    // 1. JSON round-trip with normalization & case-insensitive headers
    let req = Request::builder()
        .method("POST")
        .uri("/api/accounts/My-Team?limit=10")
        .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
        .header("x-api-key", "  secret-key  ")
        .header("X-Retry-Count", "2")
        .body(Body::from(
            r#"{"email":"  Alice@Example.COM ","displayName":"  Alice  "}"#,
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    assert_eq!(res.headers().get(CONTENT_TYPE).unwrap(), CONTENT_TYPE_JSON);
    let raw = to_bytes(res.into_body(), 1024 * 64).await.unwrap();
    let view: AccountView = serde_json::from_slice(&raw).unwrap();
    assert_eq!(view.slug, "my-team");
    assert_eq!(view.email, "alice@example.com");
    assert_eq!(view.limit, 10);
    assert_eq!(view.key_len, 12); // "secret-key".len() (10) + retry_count (2)

    // 2. MessagePack request + MessagePack response negotiation
    let mp_body = encode(
        CreateAccountBody {
            email: "  Bob@Example.COM ".into(),
            display_name: "Bob".into(),
        },
        Format::Binary,
        1024 * 64,
    )
    .unwrap();
    let req_mp = Request::builder()
        .method("POST")
        .uri("/api/accounts/bob-org?limit=5")
        .header(CONTENT_TYPE, CONTENT_TYPE_MSGPACK)
        .header(ACCEPT, CONTENT_TYPE_MSGPACK)
        .header("X-Api-Key", "secret-key")
        .body(Body::from(mp_body))
        .unwrap();
    let res_mp = app.clone().oneshot(req_mp).await.unwrap();
    assert_eq!(res_mp.status(), StatusCode::CREATED);
    assert_eq!(
        res_mp.headers().get(CONTENT_TYPE).unwrap(),
        CONTENT_TYPE_MSGPACK
    );
    let raw_mp = to_bytes(res_mp.into_body(), 1024 * 64).await.unwrap();
    let view_mp: AccountView = decode(&raw_mp, Format::Binary, 1024 * 64).unwrap();
    assert_eq!(view_mp.email, "bob@example.com");
    assert_eq!(view_mp.slug, "bob-org");

    // 3. 204 No Content unit response
    let del_ok = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/accounts/my-team")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_ok.status(), StatusCode::NO_CONTENT);
    assert!(to_bytes(del_ok.into_body(), 1024).await.unwrap().is_empty());

    // 4. 404 from PactumError::not_found
    let del_missing = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/accounts/missing")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_missing.status(), StatusCode::NOT_FOUND);

    // 5. Mounted /openapi.json
    let openapi_res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(openapi_res.status(), StatusCode::OK);
    let spec_bytes = to_bytes(openapi_res.into_body(), 1024 * 64).await.unwrap();
    let spec: serde_json::Value = serde_json::from_slice(&spec_bytes).unwrap();
    assert_eq!(spec["openapi"], "3.1.0");
}

#[tokio::test]
async fn error_status_mapping_covers_400_413_422_and_503() {
    let app = Router::new()
        .route(
            "/small",
            post(|Pactum(body): Pactum<CreateAccountBody, 32>| async move {
                PactumResponse::ok(body)
            }),
        )
        .route(
            "/scoped",
            post(
                |PactumScoped(body, _): PactumScoped<Server, CreateAccountBody>| async move {
                    PactumResponse::ok(body)
                },
            ),
        )
        .route(
            "/async",
            post(
                |_state: State<TestStore>,
                 PactumAsync(body, _): PactumAsync<TestStore, Server, CreateAccountBody>| async move {
                    PactumResponse::ok(body)
                },
            ),
        )
        .with_state(TestStore {
            taken: Arc::new(vec!["taken@example.com".into()]),
            fail_host: false,
        });

    // 400 Codec error
    let res_400 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scoped")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .body(Body::from("{not json"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_400.status(), StatusCode::BAD_REQUEST);

    // 413 FrameTooLarge
    let res_413 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/small")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .body(Body::from(
                    r#"{"email":"alice@example.com","displayName":"Alice Long Name"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_413.status(), StatusCode::PAYLOAD_TOO_LARGE);

    // 422 Scoped Server check (displayName len 2 passes shared min=2, fails server min=3)
    let res_422_scoped = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scoped")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .body(Body::from(r#"{"email":"alice@example.com","displayName":"Al"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_422_scoped.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let err_body: serde_json::Value =
        serde_json::from_slice(&to_bytes(res_422_scoped.into_body(), 4096).await.unwrap()).unwrap();
    assert_eq!(err_body["issues"][0]["field"], "displayName");

    // 422 Async resolver EMAIL_TAKEN
    let res_422_async = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/async")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .body(Body::from(
                    r#"{"email":"  TAKEN@Example.com ","displayName":"Alice"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_422_async.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let async_err: serde_json::Value =
        serde_json::from_slice(&to_bytes(res_422_async.into_body(), 4096).await.unwrap()).unwrap();
    assert_eq!(async_err["issues"][0]["code"], "EMAIL_TAKEN");
    assert_eq!(async_err["issues"][0]["field"], "email");

    // 503 Host error when resolver fails
    let failing_app = Router::new()
        .route(
            "/async",
            post(
                |PactumAsync(body, _): PactumAsync<TestStore, Server, CreateAccountBody>| async move {
                    PactumResponse::ok(body)
                },
            ),
        )
        .with_state(TestStore {
            taken: Arc::new(Vec::new()),
            fail_host: true,
        });
    let res_503 = failing_app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/async")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .body(Body::from(
                    r#"{"email":"alice@example.com","displayName":"Alice"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_503.status(), StatusCode::SERVICE_UNAVAILABLE);
}

// --- Post-merge review regression tests ---

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Health {
    pub ok: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct OrgPostParams {
    #[norm(trim, lowercase)]
    #[check(slug)]
    pub org_id: String,
    #[check(number(min = 1))]
    pub post_id: i64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct RepeatedQuery {
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub ids: Option<Vec<i64>>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct MultiHeaders {
    #[serde(rename = "X-Tag", default)]
    pub tags: Vec<String>,
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
pub struct FloatHeader {
    #[serde(rename = "X-Ratio")]
    pub ratio: f64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct FlattenedHeaders {
    #[serde(flatten)]
    pub inner: InnerFlatHeader,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct InnerFlatHeader {
    #[serde(rename = "x-trace-id")]
    pub trace_id: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct EchoSummary {
    pub org_id: String,
    pub post_id: i64,
    pub tags: Vec<String>,
    pub ids: Vec<i64>,
    pub header_tags: Vec<String>,
}

// Submodule referencing `super::Health` and an op whose PascalCase name equals the model name (`Health`).
mod shadow_and_scope {
    use pactum::contract;

    contract! {
        name: "shadow_demo",
        operations: [
            health() -> super::Health @ GET "/health" = 200,
            org_post() -> super::EchoSummary
                @ GET "/orgs/{org_id}/posts/{post_id}" = 200
                params super::OrgPostParams
                query super::RepeatedQuery
                headers super::MultiHeaders,
        ],
        models: [super::Health, super::OrgPostParams, super::RepeatedQuery, super::MultiHeaders, super::EchoSummary],
    }
}

#[tokio::test]
async fn ops_module_does_not_shadow_models_and_works_in_submodules_and_fn_scopes() {
    // Also prove contract! works inside a function scope (same scope as rustdoc doctests).
    #[export]
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
    pub struct LocalPing {
        pub pong: bool,
    }
    contract! {
        name: "local_fn_demo",
        operations: [
            local_ping() -> LocalPing @ GET "/ping" = 200,
        ],
        models: [LocalPing],
    }

    let app = Router::new()
        .pactum_route::<shadow_and_scope::ops::Health, _, _>(|| async {
            Ok::<Health, PactumError>(Health { ok: true })
        })
        .pactum_route::<ops::LocalPing, _, _>(|| async {
            Ok::<LocalPing, PactumError>(LocalPing { pong: true })
        });

    let res = app
        .clone()
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let h: Health = serde_json::from_slice(&to_bytes(res.into_body(), 1024).await.unwrap()).unwrap();
    assert!(h.ok);

    let res_ping = app
        .oneshot(Request::builder().uri("/ping").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res_ping.status(), StatusCode::OK);
}

#[tokio::test]
async fn strict_content_type_rejects_text_plain_xml_and_missing_with_415() {
    let app = Router::new().pactum_route::<ops::CreateAccount, _, _>(create_account_handler);

    for bad_ct in [None, Some("text/plain"), Some("application/xml")] {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/api/accounts/my-team?limit=5")
            .header("X-Api-Key", "secret-key");
        if let Some(ct) = bad_ct {
            builder = builder.header(CONTENT_TYPE, ct);
        }
        let req = builder
            .body(Body::from(
                r#"{"email":"alice@example.com","displayName":"Alice"}"#,
            ))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(res.into_body(), 4096).await.unwrap()).unwrap();
        assert_eq!(body["code"], "UNSUPPORTED_MEDIA_TYPE");
    }
}

#[tokio::test]
async fn repeated_query_camelcase_path_and_multi_value_headers_work_end_to_end() {
    let app = Router::new().pactum_route::<shadow_and_scope::ops::OrgPost, _, _>(
        |input: OpInput<shadow_and_scope::ops::OrgPost>| async move {
            Ok::<EchoSummary, PactumError>(EchoSummary {
                org_id: input.params.org_id,
                post_id: input.params.post_id,
                tags: input.query.tags,
                ids: input.query.ids.unwrap_or_default(),
                header_tags: input.headers.tags,
            })
        },
    );

    let req = Request::builder()
        .method("GET")
        .uri("/orgs/Acme-Corp/posts/42?tags=rust&tags=axum&ids=1&ids=2")
        .header("X-Tag", "alpha")
        .header("X-Tag", "beta")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let out: EchoSummary =
        serde_json::from_slice(&to_bytes(res.into_body(), 4096).await.unwrap()).unwrap();
    assert_eq!(out.org_id, "acme-corp");
    assert_eq!(out.post_id, 42);
    assert_eq!(out.tags, vec!["rust", "axum"]);
    assert_eq!(out.ids, vec![1, 2]);
    assert_eq!(out.header_tags, vec!["alpha", "beta"]);
}

#[tokio::test]
async fn missing_path_params_maps_to_500_and_headers_edge_cases_are_safe() {
    use axum::extract::FromRequestParts;
    use axum::http::HeaderValue;
    use axum::routing::get;
    use pactum_axum::{PactumHeaders, PactumPath};

    // Calling PactumPath without router UrlParams triggers RawPathParamsRejection::MissingPathParams -> 500.
    let (mut parts, _body) = Request::builder()
        .uri("/no-params")
        .body(Body::empty())
        .unwrap()
        .into_parts();
    let err = PactumPath::<AccountParams>::from_request_parts(&mut parts, &())
        .await
        .unwrap_err();
    assert_eq!(err.status, StatusCode::INTERNAL_SERVER_ERROR);

    let app = Router::new()
        .route(
            "/flat-headers",
            get(|PactumHeaders(h): PactumHeaders<FlattenedHeaders>| async move {
                h.inner.trace_id
            }),
        )
        .route(
            "/float-header",
            get(|PactumHeaders(h): PactumHeaders<FloatHeader>| async move {
                format!("{}", h.ratio)
            }),
        );

    // Unrelated non-ASCII header must not abort #[serde(flatten)] header extraction.
    let res_flat = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/flat-headers")
                .header("x-trace-id", "trace-123")
                .header("x-binary-unrelated", HeaderValue::from_bytes(&[0x80, 0xff]).unwrap())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_flat.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(res_flat.into_body(), 1024).await.unwrap().as_ref(),
        b"trace-123"
    );

    // Non-finite floats in headers must be rejected with 400.
    for bad_float in ["NaN", "inf", "-inf"] {
        let res_nan = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/float-header")
                    .header("X-Ratio", bad_float)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_nan.status(), StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn op_input_scoped_and_async_enforce_server_and_resolver_rules() {
    use pactum_axum::{OpInputAsync, OpInputScoped};

    let scoped_app = Router::new().pactum_route::<ops::CreateAccount, _, _>(
        |input: OpInputScoped<Server, ops::CreateAccount>| async move {
            Ok::<AccountView, PactumError>(AccountView {
                slug: input.params.slug,
                email: input.body.email,
                limit: input.query.limit,
                key_len: input.headers.api_key.len(),
            })
        },
    );

    // "Al" passes shared min=2, fails server(string(min=3)).
    let res_scoped = scoped_app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/accounts/my-team?limit=5")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .header("X-Api-Key", "secret-key")
                .body(Body::from(
                    r#"{"email":"alice@example.com","displayName":"Al"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_scoped.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let async_app = Router::new()
        .pactum_route::<ops::CreateAccount, _, _>(
            |input: OpInputAsync<TestStore, Server, ops::CreateAccount>| async move {
                Ok::<AccountView, PactumError>(AccountView {
                    slug: input.params.slug,
                    email: input.body.email,
                    limit: input.query.limit,
                    key_len: input.headers.api_key.len(),
                })
            },
        )
        .with_state(TestStore {
            taken: Arc::new(vec!["taken@example.com".into()]),
            fail_host: false,
        });

    let res_taken = async_app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/accounts/my-team?limit=5")
                .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
                .header("X-Api-Key", "secret-key")
                .body(Body::from(
                    r#"{"email":"taken@example.com","displayName":"Alice"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_taken.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let err: serde_json::Value =
        serde_json::from_slice(&to_bytes(res_taken.into_body(), 4096).await.unwrap()).unwrap();
    assert_eq!(err["issues"][0]["code"], "EMAIL_TAKEN");
}

#[tokio::test]
async fn custom_rejection_headers_204_bodyless_arity_5_and_cached_openapi() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::extract::FromRequestParts;
    use axum::http::header::WWW_AUTHENTICATE;
    use axum::http::request::Parts;
    use axum::response::{IntoResponse, Response};
    use axum::routing::get;
    use pactum_axum::{PactumHeaders, PactumPath, PactumQuery};

    struct BearerRequired;
    impl<S: Send + Sync> FromRequestParts<S> for BearerRequired {
        type Rejection = Response;
        async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
            Err((
                StatusCode::UNAUTHORIZED,
                [(WWW_AUTHENTICATE, "Bearer realm=\"api\"")],
                "missing bearer token",
            )
                .into_response())
        }
    }

    static OPENAPI_CALLS: AtomicUsize = AtomicUsize::new(0);
    fn counting_openapi() -> Result<String, Error> {
        OPENAPI_CALLS.fetch_add(1, Ordering::SeqCst);
        contract_openapi_json()
    }
    fn failing_openapi() -> Result<String, Error> {
        Err(Error::Codec {
            reason: "secret internal schema detail".into(),
        })
    }

    let app = Router::new()
        .pactum_route::<shadow_and_scope::ops::Health, _, _>(|_auth: BearerRequired| async {
            Ok::<Health, PactumError>(Health { ok: true })
        })
        .pactum_route_with_max_frame_bytes::<shadow_and_scope::ops::OrgPost, _, _>(
            1024 * 64,
            |_s1: State<String>,
             _s2: State<String>,
             PactumPath(p): PactumPath<OrgPostParams>,
             PactumQuery(q): PactumQuery<RepeatedQuery>,
             PactumHeaders(h): PactumHeaders<MultiHeaders>| async move {
                Ok::<EchoSummary, PactumError>(EchoSummary {
                    org_id: p.org_id,
                    post_id: p.post_id,
                    tags: q.tags,
                    ids: q.ids.unwrap_or_default(),
                    header_tags: h.tags,
                })
            },
        )
        .route(
            "/raw-204",
            get(|| async { PactumResponse::with_status(StatusCode::NO_CONTENT, ()) }),
        )
        .pactum_openapi("/openapi-cached.json", counting_openapi)
        .pactum_openapi("/openapi-broken.json", failing_openapi)
        .with_state("state".to_string());

    // Non-PactumError extractor rejection preserves WWW-Authenticate header verbatim.
    let res_auth = app
        .clone()
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res_auth.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        res_auth.headers().get(WWW_AUTHENTICATE).unwrap(),
        "Bearer realm=\"api\""
    );

    // 5-extractor handler arity compiles and runs.
    let res_5 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/orgs/acme/posts/7?tags=one")
                .header("X-Tag", "h1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_5.status(), StatusCode::OK);

    // Direct PactumResponse 204 has empty body and NO Content-Type header.
    let res_204 = app
        .clone()
        .oneshot(Request::builder().uri("/raw-204").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res_204.status(), StatusCode::NO_CONTENT);
    assert!(res_204.headers().get(CONTENT_TYPE).is_none());
    assert!(to_bytes(res_204.into_body(), 1024).await.unwrap().is_empty());

    // OpenAPI renderer is cached across repeated GETs.
    for _ in 0..3 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/openapi-cached.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }
    assert_eq!(OPENAPI_CALLS.load(Ordering::SeqCst), 1);

    // Failing OpenAPI renderer returns generic 500 without leaking raw internal error details.
    let res_broken = app
        .oneshot(
            Request::builder()
                .uri("/openapi-broken.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_broken.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let broken_text =
        String::from_utf8(to_bytes(res_broken.into_body(), 4096).await.unwrap().to_vec()).unwrap();
    assert!(!broken_text.contains("secret internal schema detail"));
}
