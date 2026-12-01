#![cfg(feature = "json")]
#![allow(unexpected_cfgs)]

use serde::{Deserialize, Serialize};
use pactum::{
    contract, define_rule, describe, export, pactum_rule, ClientEnvelope, DescribeModel, Error,
    Format, Model, PactumError, PactumModel, ServerEnvelope, WireFormat,
};

define_rule! {
    pub rule tag: String => [
        norm(trim, lowercase),
        check(slug, string(min = 1, max = 24)),
    ];
}

fn no_spaces(val: &str) -> bool {
    !val.contains(' ')
}

#[pactum_rule(code = "BAD_CODE")]
fn check_code(val: &mut String) -> Result<(), &'static str> {
    *val = val.trim().to_uppercase();
    if val.len() == 4 {
        Ok(())
    } else {
        Err("must be 4 chars")
    }
}

#[export(max_frame_bytes = 65_536, reply_enum = CmdReply)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum Cmd {
    #[reply(CreatedView)]
    #[serde(rename_all = "camelCase")]
    Create {
        #[check(rule = tag)]
        slug_name: String,
        #[check(with(no_spaces, code = "HAS_SPACE", reason = "no spaces allowed"))]
        #[check(rule = check_code)]
        short_code: String,
    },
    #[reply(OkReply)]
    Ping,
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
pub struct CreatedView {
    pub id: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PactumModel)]
pub struct OkReply {
    pub ok: bool,
}

#[export]
#[describe]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Ev {
    #[serde(rename_all = "camelCase")]
    ItemAdded { id: String },
}

#[export]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct CreateBody {
    #[norm(trim)]
    #[check(string(min = 1, max = 32))]
    pub display_name: String,
}

contract! {
    name: "facade-test",
    commands: [Cmd],
    events: [Ev],
    operations: [
        create_item(CreateBody) -> CreatedView @ POST "/api/orgs/{org_id}/items" = 201,
        read_asset() -> OkReply @ GET "/assets/{*filepath}" = 200,
    ],
    models: [OkReply, CmdReply],
}

pub mod logic {
    use super::*;

    #[export]
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
    #[serde(rename_all = "camelCase")]
    pub struct LogicScore {
        pub score: u32,
        pub normalized_slug: String,
    }

    #[export]
    pub fn score_tags(prefix: &str, tags: &[String], note: Option<String>) -> Result<LogicScore, Error> {
        let normalized_slug = tag::parse(prefix.to_string()).map_err(PactumError::from_issues)?;
        let bonus = u32::from(note.as_deref().is_some_and(|n| !n.trim().is_empty())) * 10;
        Ok(LogicScore {
            score: (tags.len() as u32) * 5 + bonus,
            normalized_slug,
        })
    }

    #[export]
    pub fn check_draft_body(body: &CreateBody) -> Vec<pactum::FieldIssue> {
        let mut copy = body.clone();
        pactum::Normalize::normalize(&mut copy);
        pactum::Validate::validate(&copy).err().unwrap_or_default()
    }
}

#[test]
fn single_crate_facade_and_contract_work_end_to_end() {
    let bytes = encode_cmd(
        Cmd::Create {
            slug_name: "  Wire-One ".into(),
            short_code: " ab12 ".into(),
        },
        Format::Json,
    )
    .unwrap();
    let decoded = decode_cmd(&bytes, WireFormat::Json).unwrap();
    assert_eq!(
        decoded,
        Cmd::Create {
            slug_name: "wire-one".into(),
            short_code: "AB12".into(),
        }
    );

    #[cfg(feature = "msgpack")]
    let reply_fmt = Format::Binary;
    #[cfg(not(feature = "msgpack"))]
    let reply_fmt = Format::Json;
    let reply_bytes = encode_cmd_reply(
        CmdReply::CreatedView {
            value: CreatedView { id: "1".into() },
        },
        reply_fmt,
    )
    .unwrap();
    let reply = decode_cmd_reply(&reply_bytes, reply_fmt).unwrap();
    assert!(matches!(reply, CmdReply::CreatedView { .. }));

    assert_eq!(ev_schema().variants[0].name, "itemAdded");
    let catalog = contract_catalog();
    assert_eq!(catalog.events, vec!["itemAdded"]);
    assert_eq!(catalog.operations[0].method.as_deref(), Some("POST"));
    assert_eq!(
        catalog.operations[0].path.as_deref(),
        Some("/api/orgs/{org_id}/items")
    );
    assert_eq!(catalog.operations[0].status, Some(201));

    let pactum::RouteMeta {
        name,
        method,
        path,
        pattern,
        status,
        colon_path,
        ..
    } = Endpoint::CreateItem.route();
    assert_eq!(name, "create_item");
    assert_eq!(method, "POST");
    assert_eq!(path, "/api/orgs/{org_id}/items");
    assert_eq!(pattern, "POST /api/orgs/{org_id}/items");
    assert_eq!(status, 201);
    assert_eq!(colon_path, "/api/orgs/:org_id/items");
    assert_eq!(Endpoint::CreateItem.path(), "/api/orgs/{org_id}/items");
    assert_eq!(
        Endpoint::ALL,
        &[Endpoint::CreateItem, Endpoint::ReadAsset]
    );

    let asset = Endpoint::ReadAsset.route();
    assert_eq!(asset.path, "/assets/{*filepath}");
    assert_eq!(asset.pattern, "GET /assets/{filepath...}");
    assert_eq!(asset.colon_path, "/assets/*filepath");
    assert_eq!(
        Endpoint::ReadAsset.path_with(pactum::PathStyle::BracePath),
        "/assets/{filepath:path}"
    );
    assert_eq!(
        Endpoint::ReadAsset.path_with(pactum::PathStyle::ColonWildcard),
        "/assets/*"
    );
    assert_eq!(
        Endpoint::ReadAsset.path_with(pactum::PathStyle::Angle),
        "/assets/<path:filepath>"
    );
    assert_eq!(
        Endpoint::CreateItem.format_path(&["acme corp"]).unwrap(),
        "/api/orgs/acme%20corp/items"
    );
    assert_eq!(
        Endpoint::ReadAsset
            .format_path(&["2026/Q1 report.pdf"])
            .unwrap(),
        "/assets/2026/Q1%20report.pdf"
    );
    assert!(Endpoint::ReadAsset.format_path(&["../secret"]).is_err());

    let openapi = contract_openapi_json().unwrap();
    assert!(openapi.contains("/api/orgs/{org_id}/items"));
    assert!(openapi.contains("/assets/{filepath}"));
    assert!(!openapi.contains("/assets/{*filepath}"));
    assert!(openapi.contains("x-pactum-wildcard"));
    let tools = contract_agent_tools_json().unwrap();
    assert!(tools.contains("create_item"));

    let ts = contract_typescript().unwrap();
    assert!(ts.contains("export type Cmd ="));
    assert!(ts.contains("export type CmdName = Cmd[\"command\"];"));
    assert!(ts.contains("export type CmdReplyMap ="));
    assert!(ts.contains("export type Ev ="));
    assert!(ts.contains("export type EvType = Ev[\"type\"];"));
    assert!(ts.contains("export type CreateBody ="));
    assert!(ts.contains("export type ContractOperations ="));
    assert!(ts.contains("export type ContractOperationName = keyof ContractOperations;"));
    assert!(ts.contains("export type ContractEndpointName = \"create_item\" | \"read_asset\";"));

    let req = ClientEnvelope {
        id: "c1".into(),
        command: decoded,
    };
    let req_bytes = pactum::encode(req, Format::Json, 4096).unwrap();
    let req_dec: ClientEnvelope<Cmd> = pactum::decode(&req_bytes, Format::Json, 4096).unwrap();
    assert_eq!(req_dec.id, "c1");
    let _ = Ev::model_schema();
    let _env: ServerEnvelope<CmdReply, Ev> = ServerEnvelope::Reply {
        id: "c1".into(),
        reply,
    };

    let scored = logic::score_tags("  Hello-World ", &["a".into(), "b".into()], Some("hi".into())).unwrap();
    assert_eq!(scored.normalized_slug, "hello-world");
    assert_eq!(scored.score, 20);

    let validated = pactum::validate_model(CreateBody {
        display_name: "  Ada  ".into(),
    })
    .unwrap();
    assert_eq!(validated.display_name, "Ada");
    assert!(logic::check_draft_body(&validated).is_empty());
    assert!(!logic::check_draft_body(&CreateBody {
        display_name: "   ".into(),
    })
    .is_empty());
}
