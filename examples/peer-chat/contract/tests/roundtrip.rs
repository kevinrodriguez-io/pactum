use peer_chat_contract::{decode_peer_command, encode_peer_command, peer_command_catalog, PeerCommand};
use wire::WireFormat;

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
        WireFormat::Json,
    )
    .unwrap();
    match decode_peer_command(&bytes, WireFormat::Json).unwrap() {
        PeerCommand::Identify { handle } => assert_eq!(handle, "ada"),
        other => panic!("{other:?}"),
    }
    let err = encode_peer_command(
        PeerCommand::SendMessage {
            to_peer: "ada".into(),
            body: "   ".into(),
            client_id: "c".into(),
        },
        WireFormat::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "STRING_TOO_SHORT");
}
