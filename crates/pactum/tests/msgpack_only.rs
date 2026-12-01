#![cfg(feature = "msgpack")]
#![allow(unexpected_cfgs)]

use pactum::{contract, define_rule, export, Format, Model};
use serde::{Deserialize, Serialize};

define_rule! {
    pub rule item_code: String => [
        norm(trim, uppercase),
        check(string(min = 2, max = 16)),
    ];
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct MsgItem {
    #[check(rule = item_code)]
    pub code: String,
    #[check(number(min = 1, max = 100))]
    pub qty: u32,
}

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct MsgAck {
    pub ok: bool,
}

contract! {
    name: "msgpack-only",
    operations: [
        submit(MsgItem) -> MsgAck @ POST "/items" = 201,
    ],
    models: [MsgItem, MsgAck],
}

#[test]
fn msgpack_only_contract_round_trip() {
    let bytes = encode_msg_item(
        MsgItem {
            code: "  ab12 ".into(),
            qty: 3,
        },
        Format::Binary,
    )
    .unwrap();
    let decoded = decode_msg_item(&bytes, Format::Binary).unwrap();
    assert_eq!(decoded.code, "AB12");
    assert_eq!(decoded.qty, 3);
    assert_eq!(Endpoint::Submit.path(), "/items");
}
