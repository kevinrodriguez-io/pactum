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
