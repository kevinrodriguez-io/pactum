use napi::bindgen_prelude::*;
use napi_derive::napi;
use peer_chat_contract as contract;
use wire::WireFormat;

fn fail(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

fn format(name: String) -> Result<WireFormat> {
    match name.as_str() {
        "json" => Ok(WireFormat::Json),
        "binary" => Ok(WireFormat::Binary),
        other => Err(Error::from_reason(format!("unknown format {other}"))),
    }
}

#[napi]
pub fn peer_command_catalog() -> Result<String> {
    serde_json::to_string(&contract::peer_command_catalog()).map_err(fail)
}

#[napi]
pub fn decode_peer_command(bytes: Uint8Array, wire_format: String) -> Result<String> {
    let value = contract::decode_peer_command(bytes.as_ref(), format(wire_format)?).map_err(fail)?;
    serde_json::to_string(&value).map_err(fail)
}

#[napi]
pub fn encode_peer_event(json: String, wire_format: String) -> Result<Uint8Array> {
    let event: contract::PeerEvent = serde_json::from_str(&json).map_err(fail)?;
    contract::encode_peer_event(event, format(wire_format)?)
        .map(Uint8Array::from)
        .map_err(fail)
}

#[napi]
pub fn encode_peer_server_frame(json: String, wire_format: String) -> Result<Uint8Array> {
    let frame: contract::PeerServerFrame = serde_json::from_str(&json).map_err(fail)?;
    contract::encode_peer_server_frame(frame, format(wire_format)?)
        .map(Uint8Array::from)
        .map_err(fail)
}
