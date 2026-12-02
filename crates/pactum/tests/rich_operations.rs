#![cfg(feature = "json")]
#![allow(unexpected_cfgs)]

use pactum::{contract, export, Model};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct ItemParams {
    #[check(positive)]
    pub id: u64,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct ItemQuery {
    #[check(number(min = 1.0, max = 100.0))]
    pub limit: Option<u32>,
    pub include_archived: bool,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct RequestHeaders {
    #[serde(rename = "x-tenant-id")]
    #[norm(trim)]
    #[check(non_empty)]
    pub x_tenant_id: String,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct ItemView {
    pub id: u64,
    pub title: String,
}

contract! {
    name: "rich-ops-test",
    operations: [
        get_item() -> ItemView @ GET "/items/{id}" = 200
            params ItemParams
            query ItemQuery
            headers RequestHeaders
            errors [404, 409],
    ],
}

#[test]
fn rich_operation_metadata_flows_into_openapi_agent_tools_and_typescript() {
    let ops = contract_operations();
    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0].path_params.as_deref(), Some("ItemParams"));
    assert_eq!(ops[0].query.as_deref(), Some("ItemQuery"));
    assert_eq!(ops[0].headers.as_deref(), Some("RequestHeaders"));
    assert_eq!(ops[0].errors, vec![404, 409]);

    let openapi: Value = serde_json::from_str(&contract_openapi_json().unwrap()).unwrap();
    let get_op = &openapi["paths"]["/items/{id}"]["get"];
    let params = get_op["parameters"].as_array().expect("parameters array");

    let path_p = params
        .iter()
        .find(|p| p["in"] == "path" && p["name"] == "id")
        .expect("path param id");
    assert_eq!(path_p["schema"]["type"], "integer");
    assert_eq!(path_p["schema"]["exclusiveMinimum"], 0);

    let limit_q = params
        .iter()
        .find(|p| p["in"] == "query" && p["name"] == "limit")
        .expect("query param limit");
    assert_eq!(limit_q["required"], false);
    assert_eq!(limit_q["schema"]["type"], "integer");

    let arch_q = params
        .iter()
        .find(|p| p["in"] == "query" && p["name"] == "includeArchived")
        .expect("query param includeArchived");
    assert_eq!(arch_q["required"], true);
    assert_eq!(arch_q["schema"]["type"], "boolean");

    let hdr = params
        .iter()
        .find(|p| p["in"] == "header" && p["name"] == "x-tenant-id")
        .expect("header x-tenant-id");
    assert_eq!(hdr["required"], true);

    assert!(get_op["responses"]["200"].is_object());
    assert!(get_op["responses"]["422"].is_object());
    assert_eq!(get_op["responses"]["404"]["description"], "Not Found");
    assert_eq!(get_op["responses"]["409"]["description"], "Conflict");

    let tools: Value = serde_json::from_str(&contract_agent_tools_json().unwrap()).unwrap();
    let tool = &tools[0]["input_schema"];
    assert_eq!(tool["properties"]["id"]["x-pactum-in"], "path");
    assert_eq!(tool["properties"]["id"]["type"], "integer");
    assert_eq!(tool["properties"]["limit"]["x-pactum-in"], "query");
    assert_eq!(tool["properties"]["x-tenant-id"]["x-pactum-in"], "header");
    let req = tool["required"].as_array().unwrap();
    assert!(req.iter().any(|v| v == "id"));
    assert!(req.iter().any(|v| v == "includeArchived"));
    assert!(req.iter().any(|v| v == "x-tenant-id"));
    assert!(!req.iter().any(|v| v == "limit"));

    let ts = contract_typescript().unwrap();
    assert!(ts.contains("params: ItemParams;"), "got:\n{ts}");
    assert!(ts.contains("query: ItemQuery;"), "got:\n{ts}");
    assert!(ts.contains("headers: RequestHeaders;"), "got:\n{ts}");
    assert!(ts.contains("errors: 404 | 409;"), "got:\n{ts}");
}
