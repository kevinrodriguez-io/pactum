#![cfg(feature = "json")]
#![allow(unexpected_cfgs)]

use std::collections::{BTreeMap, HashSet};

use pactum::{contract, DescribeModel, Model, ModelKind, Normalize, Validate};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Host identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct HostId(#[norm(trim)] #[check(hostname)] String);

/// Audit metadata shared across records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct Audit {
    #[check(semver)]
    pub schema_version: String,
}

/// A deployment target.
/// Second line mentions a */ terminator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct Deployment {
    /// Primary host.
    #[check(nested)]
    pub host: HostId,
    #[check(nested)]
    pub replicas: Vec<HostId>,
    /// Retry limit.
    #[serde(default)]
    pub retries: u32,
    #[pactum(deprecated)]
    pub legacy_name: Option<String>,
    #[check(ip)]
    pub bind_ip: String,
    #[check(ipv4)]
    pub v4: String,
    #[check(ipv6)]
    pub v6: String,
    #[check(hex)]
    pub token: String,
    pub tags: HashSet<String>,
    pub labels: BTreeMap<String, Vec<String>>,
    #[serde(flatten)]
    #[check(nested)]
    pub audit: Audit,
}

/// Path parameters for deployment lookups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct DeploymentParams {
    /// Deployment identifier.
    #[check(non_empty)]
    pub id: String,
}

contract! {
    name: "phase4-test",
    operations: [
        /// Fetch a deployment.
        ///
        /// Returns the full deployment record.
        get_deployment() -> Deployment @ GET "/deployments/{id}" = 200
            params DeploymentParams
            errors [404],
        #[deprecated]
        old_list() -> Deployment @ GET "/old" = 200,
    ],
    models: [HostId, Audit],
}

fn valid_deployment() -> Deployment {
    Deployment {
        host: HostId("  Example.COM ".into()),
        replicas: vec![HostId("a.example.org".into())],
        retries: 0,
        legacy_name: None,
        bind_ip: "::1".into(),
        v4: "10.0.0.1".into(),
        v6: "2001:db8::1".into(),
        token: "deadBEEF".into(),
        tags: HashSet::new(),
        labels: BTreeMap::new(),
        audit: Audit {
            schema_version: "1.2.3-rc.1".into(),
        },
    }
}

#[test]
fn catalog_carries_docs_deprecation_newtype_default_and_flatten() {
    let catalog = contract_catalog();
    let host = catalog.models.iter().find(|m| m.name == "HostId").unwrap();
    assert_eq!(host.kind, ModelKind::Newtype);
    assert_eq!(host.doc.as_deref(), Some("Host identifier."));
    assert_eq!(host.fields.len(), 1);

    let dep = catalog.models.iter().find(|m| m.name == "Deployment").unwrap();
    assert_eq!(
        dep.doc.as_deref(),
        Some("A deployment target.\nSecond line mentions a */ terminator.")
    );
    let field = |n: &str| dep.fields.iter().find(|f| f.name == n).unwrap();
    assert_eq!(field("host").doc.as_deref(), Some("Primary host."));
    assert!(field("retries").optional, "serde(default) is optional");
    assert!(field("legacyName").deprecated);
    assert!(field("audit").flatten);

    let ops = &catalog.operations;
    let get = ops.iter().find(|o| o.name == "get_deployment").unwrap();
    assert_eq!(
        get.doc.as_deref(),
        Some("Fetch a deployment.\n\nReturns the full deployment record.")
    );
    assert!(!get.deprecated);
    assert!(ops.iter().find(|o| o.name == "old_list").unwrap().deprecated);

    let model = <Deployment as DescribeModel>::model_schema();
    assert_eq!(model.fields.len(), dep.fields.len());
}

#[test]
fn validation_covers_newtype_flatten_and_new_formats() {
    let mut ok = valid_deployment();
    ok.normalize();
    assert_eq!(ok.host.0, "Example.COM");
    assert!(ok.validate().is_ok(), "{:?}", ok.validate());

    let mut bad = valid_deployment();
    bad.host = HostId("bad_host!".into());
    bad.replicas = vec![HostId("fine.example.org".into()), HostId("-nope".into())];
    bad.bind_ip = "nope".into();
    bad.v4 = "::1".into();
    bad.v6 = "1.2.3.4".into();
    bad.token = "xyz".into();
    bad.audit.schema_version = "01.2".into();

    let issues = bad.validate().unwrap_err();
    let by_field = |f: &str| issues.iter().find(|i| i.field == f);
    assert_eq!(by_field("host").unwrap().code, "INVALID_HOSTNAME");
    assert_eq!(by_field("replicas[1]").unwrap().code, "INVALID_HOSTNAME");
    assert_eq!(by_field("bindIp").unwrap().code, "INVALID_IP");
    assert_eq!(by_field("v4").unwrap().code, "INVALID_IPV4");
    assert_eq!(by_field("v6").unwrap().code, "INVALID_IPV6");
    assert_eq!(by_field("token").unwrap().code, "INVALID_HEX");
    assert_eq!(
        by_field("schemaVersion").expect("flattened field reports flat key").code,
        "INVALID_SEMVER"
    );
    assert!(issues.iter().all(|i| !i.field.starts_with('.')));
}

#[test]
fn json_schema_openapi_agent_tools_and_typescript_render_phase4_metadata() {
    let schema: Value = serde_json::from_str(&contract_json_schema().unwrap()).unwrap();
    let defs = &schema["$defs"];
    assert_eq!(defs["HostId"]["type"], "string");
    assert_eq!(defs["HostId"]["format"], "hostname");
    assert_eq!(defs["HostId"]["description"], "Host identifier.");

    let dep = &defs["Deployment"];
    assert_eq!(
        dep["description"],
        "A deployment target.\nSecond line mentions a */ terminator."
    );
    assert_eq!(dep["properties"]["host"]["description"], "Primary host.");
    assert_eq!(dep["properties"]["legacyName"]["deprecated"], true);
    assert_eq!(dep["properties"]["v4"]["format"], "ipv4");
    assert_eq!(dep["properties"]["v6"]["format"], "ipv6");
    assert!(dep["properties"]["bindIp"]["anyOf"].is_array());
    assert!(dep["properties"]["token"]["pattern"].is_string());
    assert_eq!(dep["properties"]["tags"]["uniqueItems"], true);
    assert_eq!(dep["properties"]["labels"]["additionalProperties"]["type"], "array");
    assert!(dep["properties"].get("audit").is_none(), "flattened field is not a property");
    assert!(dep["allOf"].as_array().unwrap().iter().any(|v| v["$ref"] == "#/$defs/Audit"));
    let required = dep["required"].as_array().unwrap();
    assert!(required.iter().any(|v| v == "host"));
    assert!(!required.iter().any(|v| v == "retries"));
    assert!(defs["Audit"]["properties"]["schemaVersion"]["pattern"].is_string());

    let openapi: Value = serde_json::from_str(&contract_openapi_json().unwrap()).unwrap();
    let get = &openapi["paths"]["/deployments/{id}"]["get"];
    assert_eq!(get["summary"], "Fetch a deployment.");
    assert_eq!(
        get["description"],
        "Fetch a deployment.\n\nReturns the full deployment record."
    );
    let id_param = get["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["in"] == "path" && p["name"] == "id")
        .unwrap();
    assert_eq!(id_param["description"], "Deployment identifier.");
    assert_eq!(openapi["paths"]["/old"]["get"]["deprecated"], true);

    let tools: Value = serde_json::from_str(&contract_agent_tools_json().unwrap()).unwrap();
    let tools = tools.as_array().unwrap();
    let get_tool = tools.iter().find(|t| t["name"] == "get_deployment").unwrap();
    assert_eq!(
        get_tool["description"],
        "Fetch a deployment.\n\nReturns the full deployment record."
    );
    let old_tool = tools.iter().find(|t| t["name"] == "old_list").unwrap();
    assert_eq!(old_tool["deprecated"], true);

    let ts = contract_typescript().unwrap();
    assert!(ts.contains("/** Host identifier. */"), "got:\n{ts}");
    assert!(ts.contains("export type HostId = string;"), "got:\n{ts}");
    assert!(ts.contains("*\\/"), "doc terminator must be escaped:\n{ts}");
    assert!(!ts.contains("a */ terminator"), "got:\n{ts}");
    assert!(ts.contains("retries?: number;"), "got:\n{ts}");
    assert!(ts.contains("} & Audit;"), "flatten renders as intersection:\n{ts}");
    assert!(ts.contains("@deprecated"), "got:\n{ts}");
    assert!(ts.contains("replicas: HostId[];"), "got:\n{ts}");
}
