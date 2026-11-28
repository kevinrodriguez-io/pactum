use todos_contract::{
    decode_create_todo_body, evaluate_todo_urgency, validate_todo_draft, CreateTodoBody,
};
use wire::WireFormat;

#[test]
fn high_priority_requires_a_due_date() {
    let err = todos_contract::encode_create_todo_body(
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
fn exported_todo_logic_validates_drafts_and_scores_urgency() {
    let draft = validate_todo_draft("  Ship release ", "high", Some("".into()), "  notes ").unwrap_err();
    assert_eq!(draft.code(), "DUE_DATE_REQUIRED");

    let ok = validate_todo_draft("  Ship release ", "high", Some("2026-12-01".into()), "  notes ").unwrap();
    assert_eq!(ok.title, "Ship release");
    assert_eq!(ok.notes, "notes");

    let overdue = evaluate_todo_urgency("high", Some("2026-11-01".into()), "2026-11-27", false).unwrap();
    assert!(overdue.is_overdue);
    assert_eq!(overdue.score, 100);
    assert_eq!(overdue.label, "overdue");

    let done = evaluate_todo_urgency("high", Some("2026-11-01".into()), "2026-11-27", true).unwrap();
    assert!(!done.is_overdue);
    assert_eq!(done.score, 0);
    assert_eq!(done.label, "done");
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
