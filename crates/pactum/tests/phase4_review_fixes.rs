#![cfg(feature = "json")]
#![allow(unexpected_cfgs)]

//! Regression tests for the independent Phase 4 review findings.

use std::collections::BTreeMap;

use pactum::{contract, Model, Validate};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Pagination {
    #[serde(default)]
    pub limit: u32,
    pub cursor: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct ListQuery {
    pub q: String,
    #[serde(flatten)]
    #[check(nested)]
    pub page: Pagination,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Note(#[check(string(min = 1))] pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct MaybeName(pub Option<String>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Labels(#[check(values(non_empty))] pub BTreeMap<String, String>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Holder {
    #[check(nested)]
    pub labels: Labels,
    #[serde(flatten)]
    #[check(keys(slug), values(non_empty))]
    pub extra: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Side {
    pub x: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct UnionFlat {
    pub id: String,
    #[serde(flatten)]
    #[pactum(ts_type = "Left | Right")]
    pub side: Side,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Common {
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Shape {
    #[serde(rename_all = "camelCase")]
    Circle {
        #[serde(flatten)]
        #[check(nested)]
        common: Common,
        radius: u32,
    },
    #[pactum(ts_type = "x", deprecated)]
    Dot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Addr {
    #[check(ip, any(ipv4, ipv6))]
    pub primary: String,
    #[check(each(ip))]
    pub many: Vec<String>,
    #[pactum(ts_type = "string", deprecated)]
    pub legacy: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct Ack {
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct IdParams {
    pub id: String,
}

contract! {
    name: "review-fixes",
    operations: [
        list_items() -> Ack @ GET "/items" = 200 query ListQuery,
        post_note(Note) -> Ack @ POST "/notes" = 201,
        put_note(Note) -> Ack @ PUT "/notes/{id}" = 200 params IdParams,
    ],
    models: [Pagination, MaybeName, Labels, Holder, UnionFlat, Common, Shape, Addr],
}

#[test]
fn flattened_map_and_map_newtype_issue_paths_have_no_stray_dots() {
    let holder = Holder {
        labels: Labels(BTreeMap::from([("k".to_string(), String::new())])),
        extra: BTreeMap::from([
            ("Bad Key".to_string(), "v".to_string()),
            ("ok".to_string(), String::new()),
        ]),
    };
    let issues = holder.validate().unwrap_err();
    let fields: Vec<&str> = issues.iter().map(|i| i.field.as_str()).collect();
    assert!(fields.contains(&"labels.k"), "{fields:?}");
    assert!(fields.contains(&"Bad Key"), "{fields:?}");
    assert!(fields.contains(&"ok"), "{fields:?}");
    assert!(
        fields.iter().all(|f| !f.starts_with('.') && !f.contains("..")),
        "{fields:?}"
    );
}

#[test]
fn deprecated_inside_multi_option_pactum_attributes_is_detected() {
    let catalog = contract_catalog();
    let shape = catalog.models.iter().find(|m| m.name == "Shape").unwrap();
    let dot = shape.variants.iter().find(|v| v.name == "dot").unwrap();
    assert!(dot.deprecated, "variant: {dot:?}");
    let addr = catalog.models.iter().find(|m| m.name == "Addr").unwrap();
    let legacy = addr.fields.iter().find(|f| f.name == "legacy").unwrap();
    assert!(legacy.deprecated);
    assert_eq!(legacy.ts_type.as_deref(), Some("string"));
}

#[test]
fn json_schema_newtype_nullability_and_any_of_collisions() {
    let schema: Value = serde_json::from_str(&contract_json_schema().unwrap()).unwrap();
    let maybe = &schema["$defs"]["MaybeName"];
    let any_of = maybe["anyOf"].as_array().expect("nullable newtype anyOf");
    assert!(any_of.iter().any(|v| v["type"] == "null"), "{maybe}");
    assert!(any_of.iter().any(|v| v["type"] == "string"), "{maybe}");

    let primary = &schema["$defs"]["Addr"]["properties"]["primary"];
    let all_of = primary["allOf"].as_array().expect("conjoined anyOf");
    assert_eq!(
        all_of.iter().filter(|v| v.get("anyOf").is_some()).count(),
        2,
        "{primary}"
    );

    let many_items = &schema["$defs"]["Addr"]["properties"]["many"]["items"];
    assert!(many_items.to_string().contains("ipv4"), "ip format preserved: {many_items}");
}

#[test]
fn openapi_and_agent_tools_expand_flattened_query_and_newtype_bodies() {
    let openapi: Value = serde_json::from_str(&contract_openapi_json().unwrap()).unwrap();
    let params = openapi["paths"]["/items"]["get"]["parameters"]
        .as_array()
        .unwrap();
    let names: Vec<&str> = params.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"q") && names.contains(&"cursor") && names.contains(&"limit"));
    assert!(!names.contains(&"page"), "flattened container is not a parameter: {names:?}");
    let limit = params.iter().find(|p| p["name"] == "limit").unwrap();
    assert_eq!(limit["required"], false);

    let tools: Value = serde_json::from_str(&contract_agent_tools_json().unwrap()).unwrap();
    let tools = tools.as_array().unwrap();
    let list = tools.iter().find(|t| t["name"] == "list_items").unwrap();
    let props = list["input_schema"]["properties"].as_object().unwrap();
    assert!(props.contains_key("q") && props.contains_key("cursor") && props.contains_key("limit"));
    assert!(!props.contains_key("page"));

    let post = tools.iter().find(|t| t["name"] == "post_note").unwrap();
    assert_eq!(post["input_schema"]["type"], "string", "{post}");
    assert!(post["input_schema"].get("properties").is_none());

    let put = tools.iter().find(|t| t["name"] == "put_note").unwrap();
    let put_props = put["input_schema"]["properties"].as_object().unwrap();
    assert!(put_props.contains_key("body") && put_props.contains_key("id"), "{put}");
    assert!(!put_props.contains_key(""), "{put}");
}

#[test]
fn typescript_flatten_in_variants_and_union_parentheses() {
    let ts = contract_typescript().unwrap();
    assert!(ts.contains("} & (Left | Right);"), "got:\n{ts}");
    assert!(ts.contains("} & Common"), "flattened enum variant:\n{ts}");
    assert!(!ts.contains("common:"), "flatten must not emit a nested property:\n{ts}");
}
