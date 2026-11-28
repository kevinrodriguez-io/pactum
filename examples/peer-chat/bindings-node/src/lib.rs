use napi::bindgen_prelude::*;
use napi_derive::napi;
use peer_chat_contract as contract;

pactum::setup_napi!();

#[napi]
pub fn peer_command_catalog(env: &Env) -> Result<Unknown<'_>> {
    let value = serde_json::to_value(contract::peer_command_catalog()).map_err(fail)?;
    json_to_napi(env, &value)
}

#[napi]
pub fn contract_operations(env: &Env) -> Result<Unknown<'_>> {
    let value = serde_json::to_value(contract::contract_operations()).map_err(fail)?;
    json_to_napi(env, &value)
}

#[napi]
pub fn contract_openapi_json() -> Result<String> {
    contract::contract_openapi_json().map_err(pactum_err_to_napi)
}

#[napi]
pub fn decode_peer_command(
    env: &Env,
    bytes: Uint8Array,
    wire_format: String,
) -> Result<Unknown<'_>> {
    let fmt = parse_napi_format(&wire_format)?;
    let value = contract::decode_peer_command(bytes.as_ref(), fmt).map_err(pactum_err_to_napi)?;
    let json = serde_json::to_value(&value).map_err(fail)?;
    json_to_napi(env, &json)
}

#[napi]
pub fn encode_peer_event<'env>(
    env: &'env Env,
    event: Unknown<'env>,
    wire_format: String,
) -> Result<Uint8Array> {
    let fmt = parse_napi_format(&wire_format)?;
    let json = napi_to_json(env, event)?;
    let typed: contract::PeerEvent = serde_json::from_value(json).map_err(fail)?;
    contract::encode_peer_event(typed, fmt)
        .map(Uint8Array::from)
        .map_err(pactum_err_to_napi)
}

#[napi]
pub fn encode_peer_server_frame<'env>(
    env: &'env Env,
    frame: Unknown<'env>,
    wire_format: String,
) -> Result<Uint8Array> {
    let fmt = parse_napi_format(&wire_format)?;
    let json = napi_to_json(env, frame)?;
    let typed: contract::PeerServerFrame = serde_json::from_value(json).map_err(fail)?;
    contract::encode_peer_server_frame(typed, fmt)
        .map(Uint8Array::from)
        .map_err(pactum_err_to_napi)
}

#[napi]
pub fn extract_mentions(body: String) -> Vec<String> {
    contract::extract_mentions(&body)
}

#[napi]
pub fn validate_direct_message(from_peer: String, to_peer: String, body: String) -> Result<String> {
    contract::validate_direct_message(&from_peer, &to_peer, &body).map_err(pactum_err_to_napi)
}

fn fail(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}
