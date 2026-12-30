#![cfg(feature = "json")]
#![allow(unexpected_cfgs)]

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use pactum::{
    async_trait, decode_async, decode_async_in, decode_scoped, encode_scoped, pactum_rule,
    render_json_schema, validate_model, validate_model_async, validate_model_async_in,
    validate_model_scoped, Client, ContractCatalog, DescribeModel, Error, Format, Model, Server,
};
use serde::{Deserialize, Serialize};

fn noop_raw_waker() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker {
        noop_raw_waker()
    }
    fn wake(_: *const ()) {}
    fn wake_by_ref(_: *const ()) {}
    fn drop(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);
    RawWaker::new(std::ptr::null(), &VTABLE)
}

fn block_on<F: Future>(fut: F) -> F::Output {
    // SAFETY: `fut` is shadowed and stays pinned on the stack for the duration of this call.
    let mut fut = fut;
    let mut pinned = unsafe { Pin::new_unchecked(&mut fut) };
    // SAFETY: noop waker has no state and valid vtable functions.
    let waker = unsafe { Waker::from_raw(noop_raw_waker()) };
    let mut cx = Context::from_waker(&waker);
    loop {
        match pinned.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

#[pactum::export]
pub trait UserDirectory {
    fn normalize_domain(&self, domain: &str) -> String;
    async fn is_email_available(&self, email: &str) -> Result<bool, Error>;
    async fn is_org_allowed(&self, org_ids: &[String]) -> Result<bool, Error>;
}

#[pactum::export]
pub trait ClientCache {
    async fn seen_recently(&self, handle: &str) -> Result<bool, Error>;
}

#[pactum::export]
pub trait BillingCheck {
    async fn coupon_valid(&self, code: &str) -> Result<bool, Error>;
}

pub struct Billing;

#[pactum::export]
pub async fn register_user_check(
    email: String,
    orgs: Vec<String>,
    dir: &dyn UserDirectory,
) -> Result<String, Error> {
    let available = dir.is_email_available(&email).await?;
    if !available {
        return Err(Error::invalid("EMAIL_TAKEN", "email already in use"));
    }
    if !dir.is_org_allowed(&orgs).await? {
        return Err(Error::invalid("ORG_BLOCKED", "organization not allowed"));
    }
    let domain = email.split('@').nth(1).unwrap_or("");
    Ok(dir.normalize_domain(domain))
}

#[pactum::export]
pub async fn check_with_arc(dir: Arc<dyn UserDirectory>, email: String) -> Result<bool, Error> {
    dir.is_email_available(&email).await
}

#[pactum::export]
pub async fn check_with_multiple_resolvers(
    email: String,
    coupon: String,
    dir: &dyn UserDirectory,
    billing: &dyn BillingCheck,
) -> Result<(), Error> {
    if !dir.is_email_available(&email).await? {
        return Err(Error::field_invalid("email", "EMAIL_TAKEN", "email taken"));
    }
    if !billing.coupon_valid(&coupon).await? {
        return Err(Error::field_invalid("coupon", "INVALID_COUPON", "coupon expired"));
    }
    Ok(())
}

#[pactum::export]
#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[pactum(scope(server, resolver = UserDirectory + BillingCheck))]
pub struct MultiBoundCheckout {
    #[norm(trim, lowercase)]
    #[check(email, resolve(server::is_email_available, code = "EMAIL_TAKEN", reason = "email taken"))]
    pub email: String,
    #[check(resolve(server::coupon_valid, code = "INVALID_COUPON", reason = "coupon expired"))]
    pub coupon: String,
}

#[pactum::export(feature = "nonexistent-feature-flag")]
pub async fn stripped_fn() -> Result<(), Error> {
    Ok(())
}

#[pactum_rule(code = "RESERVED_NAME")]
async fn not_reserved_async<R: UserDirectory + ?Sized>(
    val: &str,
    _resolver: &R,
) -> Result<bool, Error> {
    Ok(val != "root" && val != "admin")
}

#[pactum::export(
    scope(server, resolver = UserDirectory),
    scope(client, resolver = ClientCache),
    scope(billing, scope_type = Billing, resolver = BillingCheck)
)]
#[derive(Debug, Clone, Serialize, Deserialize, Model)]
pub struct ChildInvite {
    #[check(email, resolve(server::is_email_available, code = "INVITE_TAKEN", reason = "invite email taken"))]
    pub email: String,
}

#[pactum::export(scope(audit))]
#[derive(Debug, Clone, Serialize, Deserialize, Model)]
pub struct AuditNote {
    #[check(string(min = 2), scope(audit, string(min = 6)))]
    pub note: String,
}

#[pactum::export(
    resolver = UserDirectory,
    scope(server, resolver = UserDirectory),
    scope(client, resolver = ClientCache),
    scope(billing, scope_type = Billing, resolver = BillingCheck)
)]
#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[constraint(
    async_with(check_cross_field_async),
    code = "CROSS_FIELD_BAD",
    reason = "cross-field check failed"
)]
pub struct SignupRequest {
    #[check(
        string(min = 3),
        server(string(min = 5, max = 40)),
        resolve(server::is_email_available, code = "EMAIL_TAKEN", reason = "email taken")
    )]
    pub email: String,

    #[check(
        string(min = 3),
        client(string(min = 4)),
        async_rule(not_reserved_async)
    )]
    pub username: String,

    #[check(
        string(min = 2),
        resolve(is_email_available, always = true, code = "BACKUP_TAKEN", reason = "backup email taken")
    )]
    pub backup_email: String,

    #[check(
        scope(billing, string(min = 4)),
        resolve(billing::coupon_valid, code = "INVALID_COUPON", reason = "coupon expired")
    )]
    pub coupon: String,

    #[check(
        resolve(client::seen_recently, code = "RECENT_HANDLE", reason = "already queued locally")
    )]
    pub local_handle: String,

    #[check(nested, async_nested)]
    pub invites: Vec<ChildInvite>,
}

async fn check_cross_field_async<R: UserDirectory + ?Sized>(
    req: &SignupRequest,
    _resolver: &R,
) -> Result<bool, Error> {
    Ok(req.email != req.backup_email)
}

#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[pactum(
    resolver = UserDirectory,
    scope(server, resolver = UserDirectory)
)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AccountAction {
    Create {
        #[check(string(min = 3), resolve(server::is_email_available, code = "EMAIL_TAKEN", reason = "taken"))]
        email: String,
    },
    Ping,
}

#[derive(Default)]
struct MockDirectory {
    taken_emails: Vec<String>,
    fail_host: bool,
    calls: AtomicUsize,
}

#[async_trait]
impl UserDirectory for MockDirectory {
    fn normalize_domain(&self, domain: &str) -> String {
        domain.to_ascii_lowercase()
    }

    async fn is_email_available(&self, email: &str) -> Result<bool, Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_host {
            return Err(Error::host("DB_DOWN", "connection pool exhausted"));
        }
        Ok(!self.taken_emails.iter().any(|t| t == email))
    }

    async fn is_org_allowed(&self, org_ids: &[String]) -> Result<bool, Error> {
        Ok(!org_ids.iter().any(|o| o == "blocked"))
    }
}

#[derive(Default)]
struct MockClientCache {
    seen: Vec<String>,
}

#[async_trait]
impl ClientCache for MockClientCache {
    async fn seen_recently(&self, handle: &str) -> Result<bool, Error> {
        Ok(!self.seen.iter().any(|h| h == handle))
    }
}

struct MockBilling;

#[async_trait]
impl BillingCheck for MockBilling {
    async fn coupon_valid(&self, code: &str) -> Result<bool, Error> {
        Ok(code == "SAVE20")
    }
}

fn valid_signup() -> SignupRequest {
    SignupRequest {
        email: "alice@example.com".into(),
        username: "alice_dev".into(),
        backup_email: "backup@example.com".into(),
        coupon: "SAVE20".into(),
        local_handle: "alice_local".into(),
        invites: vec![ChildInvite {
            email: "bob@example.com".into(),
        }],
    }
}

#[test]
fn export_async_fn_and_arc_trait_work_without_tokio() {
    let dir = MockDirectory {
        taken_emails: vec!["taken@example.com".into()],
        ..Default::default()
    };
    let domain = block_on(register_user_check(
        "User@Example.COM".into(),
        vec!["acme".into()],
        &dir,
    ))
    .unwrap();
    assert_eq!(domain, "example.com");

    let err = block_on(register_user_check(
        "taken@example.com".into(),
        vec!["acme".into()],
        &dir,
    ))
    .unwrap_err();
    assert!(matches!(err, Error::Invalid { .. }));

    let arc_dir: Arc<dyn UserDirectory> = Arc::new(MockDirectory {
        fail_host: true,
        ..Default::default()
    });
    let host_err = block_on(check_with_arc(arc_dir, "a@b.com".into())).unwrap_err();
    assert_eq!(
        host_err,
        Error::Host {
            code: "DB_DOWN".into(),
            reason: "connection pool exhausted".into(),
        }
    );
}

#[test]
fn sync_scoped_validation_isolates_server_client_and_custom_scopes() {
    let mut req = valid_signup();
    req.email = "a@b".into(); // len 3: passes base min=3, fails server min=5
    req.username = "usr".into(); // len 3: passes base min=3, fails client min=4
    req.coupon = "X".into(); // len 1: passes base, fails billing min=4

    // Base sync validation passes!
    assert!(validate_model(req.clone()).is_ok());

    // Server catches only email; client catches only username; billing catches coupon; audit ZST catches AuditNote.
    let srv_err = validate_model_scoped::<Server, _>(req.clone()).unwrap_err();
    assert_eq!(srv_err.issues().len(), 1);
    assert_eq!(srv_err.issues()[0].field, "email");

    let cli_err = validate_model_scoped::<Client, _>(req.clone()).unwrap_err();
    assert_eq!(cli_err.issues().len(), 1);
    assert_eq!(cli_err.issues()[0].field, "username");

    let bil_err = validate_model_scoped::<Billing, _>(req).unwrap_err();
    assert_eq!(bil_err.issues().len(), 1);
    assert_eq!(bil_err.issues()[0].field, "coupon");

    let short_audit = AuditNote { note: "ab".into() };
    assert!(validate_model(short_audit.clone()).is_ok());
    let aud_err = validate_audit_note_audit(short_audit).unwrap_err();
    assert_eq!(aud_err.issues().len(), 1);
    assert_eq!(aud_err.issues()[0].field, "note");

    // Generated scoped encode / decode helpers
    let bytes = encode_signup_request_client(valid_signup(), Format::Json).unwrap();
    let decoded = decode_signup_request_server(&bytes, Format::Json).unwrap();
    assert_eq!(decoded.email, "alice@example.com");

    let ok_bytes = encode_scoped::<Client, _>(valid_signup(), Format::Json, 512_000).unwrap();
    assert!(decode_scoped::<Client, SignupRequest>(&ok_bytes, Format::Json, 512_000).is_ok());

    let mut bad_client = valid_signup();
    bad_client.username = "abc".into();
    let bad_client_bytes = serde_json::to_vec(&bad_client).unwrap();
    assert!(decode_signup_request_client(&bad_client_bytes, Format::Json).is_err());
}

#[test]
fn async_validation_short_circuits_sync_errors_respects_always_and_aggregates_issues() {
    let dir = MockDirectory {
        taken_emails: vec![
            "taken@example.com".into(),
            "bob@example.com".into(),
            "b".into(),
        ],
        ..Default::default()
    };

    // 1. Default resolver scope (): email fails sync min=3, so `resolve` skipped;
    //    `backup_email` fails sync min=2 AND has `always = true`, so its async check STILL runs!
    let mut req = valid_signup();
    req.email = "a".into();
    req.backup_email = "b".into();
    let dir_calls_before = dir.calls.load(Ordering::SeqCst);
    let err = block_on(validate_model_async(req, &dir)).unwrap_err();
    // 1 call for backup_email (`always = true`)
    assert_eq!(dir.calls.load(Ordering::SeqCst) - dir_calls_before, 1);
    let fields: Vec<_> = err.issues().iter().map(|i| i.field.as_str()).collect();
    assert!(fields.contains(&"email"));
    assert!(fields.contains(&"backup_email"));

    // 2. Server scope catches email and nested invites[0].email
    let dir2 = MockDirectory {
        taken_emails: vec!["taken@example.com".into(), "bob@example.com".into()],
        ..Default::default()
    };
    let mut req2 = valid_signup();
    req2.email = "taken@example.com".into();

    let srv_err = block_on(validate_signup_request_server_async(req2, &dir2)).unwrap_err();
    let codes: Vec<_> = srv_err
        .issues()
        .iter()
        .map(|i| (i.field.as_str(), i.code.as_str()))
        .collect();
    assert!(codes.contains(&("email", "EMAIL_TAKEN")), "got {codes:?}");
    assert!(codes.contains(&("invites[0].email", "INVITE_TAKEN")), "got {codes:?}");

    // 3. Default scope runs async_rule (`not_reserved_async`) and cross-field `async_with` constraint
    let mut req3 = valid_signup();
    req3.username = "root".into();
    req3.backup_email = req3.email.clone();
    let default_err = block_on(validate_signup_request_async(req3, &dir2)).unwrap_err();
    let codes3: Vec<_> = default_err
        .issues()
        .iter()
        .map(|i| i.code.as_str())
        .collect();
    assert!(codes3.contains(&"RESERVED_NAME"), "got {codes3:?}");
    assert!(codes3.contains(&"CROSS_FIELD_BAD"), "got {codes3:?}");

    // 4. Client scope + Billing scope + decode_async_in
    let cli_cache = MockClientCache {
        seen: vec!["alice_local".into()],
    };
    let cli_err = block_on(validate_model_async_in::<Client, _, _>(
        valid_signup(),
        &cli_cache,
    ))
    .unwrap_err();
    assert_eq!(cli_err.issues()[0].code, "RECENT_HANDLE");

    let billing_err = block_on(validate_signup_request_billing_async(
        SignupRequest {
            coupon: "BADCODE".into(),
            ..valid_signup()
        },
        &MockBilling,
    ))
    .unwrap_err();
    assert_eq!(billing_err.issues()[0].code, "INVALID_COUPON");

    // 5. Enum async validation & decode_async / decode_async_in
    let action_bytes = serde_json::to_vec(&AccountAction::Create {
        email: "taken@example.com".into(),
    })
    .unwrap();
    let enum_err = block_on(decode_async_in::<Server, AccountAction, _>(
        &action_bytes,
        Format::Json,
        512_000,
        &dir2,
    ))
    .unwrap_err();
    assert_eq!(enum_err.issues()[0].code, "EMAIL_TAKEN");

    let ok_bytes = serde_json::to_vec(&valid_signup()).unwrap();
    let ok_decoded: SignupRequest = block_on(decode_async_in::<Billing, SignupRequest, _>(
        &ok_bytes,
        Format::Json,
        512_000,
        &MockBilling,
    ))
    .unwrap();
    assert_eq!(ok_decoded.coupon, "SAVE20");
    let _ = block_on(decode_async::<SignupRequest, _>(
        &ok_bytes,
        Format::Json,
        512_000,
        &dir2,
    ))
    .unwrap();
}

#[test]
fn host_error_short_circuits_immediately() {
    let dir = MockDirectory {
        fail_host: true,
        ..Default::default()
    };
    let err = block_on(validate_model_async_in::<Server, _, _>(
        valid_signup(),
        &dir,
    ))
    .unwrap_err();
    assert_eq!(
        err,
        Error::Host {
            code: "DB_DOWN".into(),
            reason: "connection pool exhausted".into(),
        }
    );
}

#[test]
fn schema_metadata_and_json_schema_preserve_scope_without_leaking_into_shared_keywords() {
    let meta = SignupRequest::model_schema();
    let email_field = meta.fields.iter().find(|f| f.name == "email").unwrap();

    assert!(email_field
        .invariants
        .iter()
        .any(|inv| inv.kind == "string_min" && inv.scope.is_none()));
    assert!(email_field
        .invariants
        .iter()
        .any(|inv| inv.kind == "string_min" && inv.scope.as_deref() == Some("server")));
    assert!(email_field
        .invariants
        .iter()
        .any(|inv| inv.kind == "async_check" && inv.scope.as_deref() == Some("server")));

    let catalog = ContractCatalog {
        name: "test".into(),
        version: "0.1.0".into(),
        commands: vec![],
        operations: vec![],
        events: vec![],
        models: vec![meta],
    };
    let jschema: serde_json::Value =
        serde_json::from_str(&render_json_schema(&catalog).unwrap()).unwrap();
    let props = jschema["$defs"]["SignupRequest"]["properties"]
        .as_object()
        .unwrap();
    // Shared JSON Schema `minLength` for `email` must remain 3 (not overwritten by server's string(min = 5))!
    assert_eq!(props["email"]["minLength"], serde_json::json!(3));
    let rules = props["email"]["x-pactum-rules"].as_array().unwrap();
    assert!(rules
        .iter()
        .any(|r| r["kind"] == "async_check" && r["scope"] == "server"));
}

struct CombinedAppState {
    dir: MockDirectory,
    billing: MockBilling,
}

#[async_trait]
impl UserDirectory for CombinedAppState {
    fn normalize_domain(&self, domain: &str) -> String {
        self.dir.normalize_domain(domain)
    }

    async fn is_email_available(&self, email: &str) -> Result<bool, Error> {
        self.dir.is_email_available(email).await
    }

    async fn is_org_allowed(&self, org_ids: &[String]) -> Result<bool, Error> {
        self.dir.is_org_allowed(org_ids).await
    }
}

#[async_trait]
impl BillingCheck for CombinedAppState {
    async fn coupon_valid(&self, code: &str) -> Result<bool, Error> {
        self.billing.coupon_valid(code).await
    }
}

#[test]
fn multi_bound_resolver_and_multi_resolver_async_fn_work() {
    let state = CombinedAppState {
        dir: MockDirectory {
            taken_emails: vec!["taken@example.com".into()],
            ..Default::default()
        },
        billing: MockBilling,
    };

    let ok = block_on(validate_model_async_in::<Server, _, _>(
        MultiBoundCheckout {
            email: "  Alice@Example.COM ".into(),
            coupon: "SAVE20".into(),
        },
        &state,
    ))
    .unwrap();
    assert_eq!(ok.email, "alice@example.com");

    let err = block_on(validate_model_async_in::<Server, _, _>(
        MultiBoundCheckout {
            email: "taken@example.com".into(),
            coupon: "EXPIRED".into(),
        },
        &state,
    ))
    .unwrap_err();
    let codes: Vec<_> = err
        .issues()
        .iter()
        .map(|i| (i.field.as_str(), i.code.as_str()))
        .collect();
    assert!(codes.contains(&("email", "EMAIL_TAKEN")), "got {codes:?}");
    assert!(codes.contains(&("coupon", "INVALID_COUPON")), "got {codes:?}");

    block_on(check_with_multiple_resolvers(
        "alice@example.com".into(),
        "SAVE20".into(),
        &state.dir,
        &state.billing,
    ))
    .unwrap();
    let fn_err = block_on(check_with_multiple_resolvers(
        "alice@example.com".into(),
        "EXPIRED".into(),
        &state.dir,
        &state.billing,
    ))
    .unwrap_err();
    assert_eq!(fn_err.code(), "INVALID_COUPON");
}
