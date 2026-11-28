use kanban_contract::{
    allowed_next_columns, contract_openapi_json, decode_board_command, decode_board_server_frame,
    decode_create_card_body, encode_board_command, encode_board_server_frame,
    encode_create_card_body, validate_card_draft, validate_card_move, wip_remaining, BoardCommand,
    BoardEvent, BoardServerFrame, CardView, CreateCardBody, Endpoint,
};
use wire::WireFormat;

#[test]
fn card_and_ws_board_roundtrip_and_openapi() {
    let encoded = encode_create_card_body(
        CreateCardBody {
            title: "  Ship WebSocket notifications ".into(),
            column: " DOING ".into(),
            assignee: Some("  Alice_Dev ".into()),
        },
        WireFormat::Json,
    )
    .unwrap();
    let decoded = decode_create_card_body(&encoded, WireFormat::Json).unwrap();
    assert_eq!(decoded.title, "Ship WebSocket notifications");
    assert_eq!(decoded.column, "doing");
    assert_eq!(decoded.assignee.as_deref(), Some("alice_dev"));

    let bad = encode_create_card_body(
        CreateCardBody {
            title: "Task".into(),
            column: "todo".into(),
            assignee: Some(" @bad ".into()),
        },
        WireFormat::Json,
    );
    assert!(bad.is_err());

    let cmd_bytes = encode_board_command(
        BoardCommand::MoveCard {
            id: 42,
            column: " DONE ".into(),
        },
        WireFormat::Json,
    )
    .unwrap();
    let cmd = decode_board_command(&cmd_bytes, WireFormat::Json).unwrap();
    assert_eq!(
        cmd,
        BoardCommand::MoveCard {
            id: 42,
            column: "done".into(),
        }
    );

    let frame_bytes = encode_board_server_frame(
        BoardServerFrame::Event {
            event: BoardEvent::CardCreated {
                card: CardView {
                    id: 1,
                    title: decoded.title,
                    column: decoded.column,
                    assignee: decoded.assignee,
                },
            },
        },
        WireFormat::Json,
    )
    .unwrap();
    let frame = decode_board_server_frame(&frame_bytes, WireFormat::Json).unwrap();
    assert!(matches!(
        frame,
        BoardServerFrame::Event {
            event: BoardEvent::CardCreated { .. }
        }
    ));

    assert_eq!(Endpoint::DeleteCard.format_path(&["42"]).unwrap(), "/api/cards/42");
    let oa = contract_openapi_json().unwrap();
    assert!(oa.contains("/api/cards/{id}"));
}

#[test]
fn exported_kanban_logic_enforces_workflow_and_wip_rules() {
    assert_eq!(wip_remaining(1), 2);
    let draft = validate_card_draft("  Ship docs ", " DOING ", Some(" Ada ".into()), 2).unwrap();
    assert_eq!(draft.title, "Ship docs");
    assert_eq!(draft.column, "doing");
    assert_eq!(draft.assignee.as_deref(), Some("ada"));

    let no_assignee = validate_card_draft("Task", "doing", None, 0).unwrap_err();
    assert_eq!(no_assignee.code(), "ASSIGNEE_REQUIRED");

    let skip = validate_card_move("todo", "done", Some("ada".into()), 0).unwrap_err();
    assert_eq!(skip.code(), "SKIP_DOING");

    assert_eq!(
        allowed_next_columns("todo", Some("ada".into()), 1),
        vec!["doing"]
    );
}
