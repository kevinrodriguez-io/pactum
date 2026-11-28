//! Shared Kanban business rules exported alongside the contract (outside `wire::contract!`).

use wire::{export, WireError};

use crate::CreateCardBody;

/// Remaining capacity in `"doing"` before hitting the WIP limit.
#[export]
pub fn wip_remaining(doing_count: u32) -> u32 {
    kanban_logic::wip_remaining(doing_count)
}

/// Validate a draft card against column, assignee, and WIP-limit business rules.
#[export]
pub fn validate_card_draft(
    title: &str,
    column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Result<CreateCardBody, WireError> {
    let (title, column, assignee) =
        kanban_logic::validate_new_card(title, column, assignee, doing_count)?;
    Ok(CreateCardBody {
        title,
        column,
        assignee,
    })
}

/// Enforce Kanban transition, assignee, and WIP-limit policies when moving a card.
#[export]
pub fn validate_card_move(
    from_column: &str,
    to_column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Result<String, WireError> {
    kanban_logic::validate_card_move(from_column, to_column, assignee, doing_count)
}

/// Return the valid target columns for a card given its current column, assignee, and WIP count.
#[export]
pub fn allowed_next_columns(
    current_column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Vec<String> {
    kanban_logic::allowed_next_columns(current_column, assignee, doing_count)
}
