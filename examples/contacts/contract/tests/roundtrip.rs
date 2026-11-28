use contacts_contract::{
    contract_openapi_json, decode_create_contact_body, encode_create_contact_body,
    CreateContactBody,
};
use wire::WireFormat;

#[test]
fn contacts_contract_validates_and_emits_openapi() {
    let bytes = encode_create_contact_body(
        CreateContactBody {
            handle: "  Ada_99 ".into(),
            full_name: " Ada Lovelace ".into(),
            reach_at: "ada@example.com".into(),
            tags: vec![" Rust ".into(), "systems".into()],
        },
        WireFormat::Json,
    )
    .unwrap();
    let decoded = decode_create_contact_body(&bytes, WireFormat::Json).unwrap();
    assert_eq!(decoded.handle, "ada_99");
    assert_eq!(decoded.full_name, "Ada Lovelace");
    assert_eq!(decoded.tags, vec!["rust", "systems"]);

    let err = encode_create_contact_body(
        CreateContactBody {
            handle: "ada".into(),
            full_name: "placeholder".into(),
            reach_at: "not-email-or-phone".into(),
            tags: vec![],
        },
        WireFormat::Json,
    )
    .unwrap_err();
    assert_eq!(err.code(), "PLACEHOLDER_NAME");
    assert!(err.violations().iter().any(|v| v.field == "reachAt" && v.code == "ANY_FAILED"));

    let openapi = contract_openapi_json().unwrap();
    assert!(openapi.contains("\"openapi\": \"3.1.0\""));
    assert!(openapi.contains("\"/api/contacts\""));
    assert!(openapi.contains("\"/api/contacts/{id}\""));
}
