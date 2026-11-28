//! Shared peer-chat business logic exported alongside the contract (outside `wire::contract!`).

use std::collections::HashSet;

use wire::{export, WireError};

use crate::{message_body, peer_handle};

/// Extract unique, normalized `@handle` mentions from a chat message body in order of appearance.
#[export]
pub fn extract_mentions(body: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for token in body.split_whitespace() {
        let Some(rest) = token.strip_prefix('@') else {
            continue;
        };
        let trimmed = rest.trim_end_matches(|ch: char| {
            matches!(ch, '.' | ',' | '!' | '?' | ':' | ';' | ')')
        });
        let mut handle = trimmed.to_string();
        if peer_handle(&mut handle).is_ok() && seen.insert(handle.clone()) {
            out.push(handle);
        }
    }
    out
}

/// Normalize sender/recipient/body and enforce direct-message business rules (e.g. no self-DMs).
#[export]
pub fn validate_direct_message(
    from_peer: &str,
    to_peer: &str,
    body: &str,
) -> Result<String, WireError> {
    let mut from = from_peer.to_string();
    peer_handle(&mut from)
        .map_err(|msg| WireError::field_invalid("fromPeer", "INVALID_HANDLE", msg))?;

    let mut to = to_peer.to_string();
    peer_handle(&mut to)
        .map_err(|msg| WireError::field_invalid("toPeer", "INVALID_HANDLE", msg))?;

    if from == to {
        return Err(WireError::field_invalid(
            "toPeer",
            "SELF_MESSAGE",
            "cannot send a direct message to yourself",
        ));
    }

    message_body::parse(body.to_string()).map_err(WireError::from_issues)
}
