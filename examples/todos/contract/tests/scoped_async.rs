use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use pactum::{async_trait, Error, Format};
use todos_contract::{
    decode_create_user_body_server_async, encode_create_user_body, encode_create_user_body_client,
    CreateUserBody, UserStore,
};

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
    let mut fut = fut;
    let mut pinned = unsafe { Pin::new_unchecked(&mut fut) };
    let waker = unsafe { Waker::from_raw(noop_raw_waker()) };
    let mut cx = Context::from_waker(&waker);
    loop {
        match pinned.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

struct MockUserStore {
    taken: Vec<String>,
    fail_host: bool,
}

#[async_trait]
impl UserStore for MockUserStore {
    async fn email_available(&self, email: &str) -> Result<bool, Error> {
        if self.fail_host {
            return Err(Error::host("DB_ERROR", "sqlite pool unavailable"));
        }
        Ok(!self.taken.iter().any(|existing| existing == email))
    }
}

#[test]
fn client_scope_adds_client_only_check_without_affecting_server() {
    let single_char_name = CreateUserBody {
        email: "Ada@Example.COM".into(),
        display_name: "A".into(),
    };

    // Base wire contract & server scope accept 1-char display names.
    let raw = encode_create_user_body(single_char_name.clone(), Format::Json).unwrap();
    let store = MockUserStore {
        taken: Vec::new(),
        fail_host: false,
    };
    let decoded = block_on(decode_create_user_body_server_async(&raw, Format::Json, &store))
        .expect("server scope accepts 1-char displayName");
    assert_eq!(decoded.email, "ada@example.com");
    assert_eq!(decoded.display_name, "A");

    // Client scope enforces client-only UX check (string(min = 2)).
    let err = encode_create_user_body_client(single_char_name, Format::Json).unwrap_err();
    assert_eq!(err.issues().len(), 1);
    assert_eq!(err.issues()[0].field, "displayName");
}

#[test]
fn server_async_scope_checks_email_uniqueness_and_surfaces_host_errors() {
    let payload = br#"{"email":"  Ada@Example.COM ","displayName":"Ada"}"#;

    let taken_store = MockUserStore {
        taken: vec!["ada@example.com".into()],
        fail_host: false,
    };
    let invalid_err =
        block_on(decode_create_user_body_server_async(payload, Format::Json, &taken_store))
            .unwrap_err();
    assert!(matches!(invalid_err, Error::Invalid { .. }));
    assert_eq!(invalid_err.code(), "EMAIL_TAKEN");

    let down_store = MockUserStore {
        taken: Vec::new(),
        fail_host: true,
    };
    let host_err =
        block_on(decode_create_user_body_server_async(payload, Format::Json, &down_store))
            .unwrap_err();
    assert_eq!(
        host_err,
        Error::Host {
            code: "DB_ERROR".into(),
            reason: "sqlite pool unavailable".into(),
        }
    );
}
