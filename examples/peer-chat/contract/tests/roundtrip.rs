use peer_chat_contract::{
    decode_peer_command, encode_peer_command, extract_mentions, peer_command_catalog,
    validate_direct_message, PeerCommand,
};
use pactum::Format;

#[test]
fn catalog_names_replies() {
    let catalog = peer_command_catalog();
    assert!(catalog.iter().any(|c| c.name == "sendMessage" && c.reply == "MessageAck"));
    assert!(catalog.iter().any(|c| c.name == "identify" && c.reply == "SessionReady"));
}

#[test]
fn handle_is_normalized_and_empty_body_fails() {
    let bytes = encode_peer_command(
        PeerCommand::Identify { handle: "Ada".into() },
        Format::Json,
    )
    .unwrap();
    match decode_peer_command(&bytes, Format::Json).unwrap() {
        PeerCommand::Identify { handle } => assert_eq!(handle, "ada"),
        other => panic!("{other:?}"),
    }
    let err = encode_peer_command(
        PeerCommand::SendMessage {
            to_peer: "ada".into(),
            body: "   ".into(),
            client_id: "c".into(),
        },
        Format::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "STRING_TOO_SHORT");
}

#[test]
fn exported_peer_logic_extracts_mentions_and_rejects_self_dm() {
    assert_eq!(
        extract_mentions("Hey @Ada and @bea, cc @ada! Ignore user@example.com"),
        vec!["ada", "bea"]
    );

    let ok = validate_direct_message(" Ada ", "BEA", "  hello! ").unwrap();
    assert_eq!(ok, "hello!");

    let err = validate_direct_message("Ada", "ada", "hello").unwrap_err();
    assert_eq!(err.code(), "SELF_MESSAGE");
}

#[test]
fn generated_typescript_contract_matches_snapshot() {
    let actual = peer_chat_contract::contract_typescript().expect("typescript contract renders");
    let ts_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../backend-node/src/contract.generated.d.ts");
    if std::env::var("PACTUM_UPDATE_TS").as_deref() == Ok("1") {
        std::fs::write(&ts_path, &actual).expect("write backend-node/src/contract.generated.d.ts");
    }
    let expected = std::fs::read_to_string(&ts_path)
        .expect("backend-node/src/contract.generated.d.ts must exist (run PACTUM_UPDATE_TS=1)");
    assert_eq!(
        actual, expected,
        "backend-node/src/contract.generated.d.ts is out of date; re-run with PACTUM_UPDATE_TS=1"
    );
}
