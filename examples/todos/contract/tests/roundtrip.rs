use todos_contract::{decode_create_todo_body, encode_create_todo_body, CreateTodoBody};
use wire::WireFormat;

#[test]
fn high_priority_requires_a_due_date() {
    let err = encode_create_todo_body(
        CreateTodoBody {
            title: "Ship".into(),
            priority: "high".into(),
            due_date: None,
            notes: String::new(),
        },
        WireFormat::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "DUE_DATE_REQUIRED");
}

#[test]
fn email_is_lowercased() {
    let bytes = todos_contract::encode_create_user_body(
        todos_contract::CreateUserBody {
            email: "Ada@Example.COM".into(),
            display_name: "Ada".into(),
        },
        WireFormat::Json,
    )
    .unwrap();
    let user = todos_contract::decode_create_user_body(&bytes, WireFormat::Json).unwrap();
    assert_eq!(user.email, "ada@example.com");
    let _ = decode_create_todo_body;
}
