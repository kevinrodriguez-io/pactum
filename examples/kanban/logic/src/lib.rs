//! Pure Kanban domain logic shared across server and clients.
//! Zero IO, zero transport types, zero FFI dependencies.

use wire::{define_rule, WireError};

/// Maximum concurrent cards allowed in the `"doing"` column.
pub const DOING_WIP_LIMIT: u32 = 3;

define_rule! {
    pub rule column_id: String => [
        norm(trim, lowercase),
        check(one_of("todo", "doing", "done")),
    ];

    pub rule assignee_handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 24), charset("a-z0-9_-")),
    ];
}

/// Remaining capacity in the `"doing"` column before the WIP limit is reached.
pub fn wip_remaining(doing_count: u32) -> u32 {
    DOING_WIP_LIMIT.saturating_sub(doing_count)
}

/// Normalize and validate a new Kanban card against column, assignee, and WIP-limit policies.
pub fn validate_new_card(
    title: &str,
    column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Result<(String, String, Option<String>), WireError> {
    let trimmed_title = title.trim().to_string();
    let title_len = trimmed_title.chars().count();
    if title_len == 0 {
        return Err(WireError::field_invalid(
            "title",
            "STRING_TOO_SHORT",
            "title must be at least 1 character",
        ));
    }
    if title_len > 120 {
        return Err(WireError::field_invalid(
            "title",
            "STRING_TOO_LONG",
            "title must be at most 120 characters",
        ));
    }

    let col = column_id::parse(column.to_string()).map_err(WireError::from_issues)?;
    let normalized_assignee = match assignee {
        Some(raw) if !raw.trim().is_empty() => {
            Some(assignee_handle::parse(raw).map_err(WireError::from_issues)?)
        }
        _ => None,
    };

    if col == "doing" && normalized_assignee.is_none() {
        return Err(WireError::field_invalid(
            "assignee",
            "ASSIGNEE_REQUIRED",
            "cards in doing must have an assignee",
        ));
    }
    if col == "doing" && doing_count >= DOING_WIP_LIMIT {
        return Err(WireError::field_invalid(
            "column",
            "WIP_LIMIT_REACHED",
            "doing column is at its 3-card WIP limit",
        ));
    }

    Ok((trimmed_title, col, normalized_assignee))
}

/// Enforce Kanban workflow transitions, ownership, and WIP limit when moving an existing card.
pub fn validate_card_move(
    from_column: &str,
    to_column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Result<String, WireError> {
    let from = column_id::parse(from_column.to_string()).map_err(WireError::from_issues)?;
    let to = column_id::parse(to_column.to_string()).map_err(WireError::from_issues)?;

    if from == to {
        return Err(WireError::field_invalid(
            "column",
            "SAME_COLUMN",
            "card is already in that column",
        ));
    }
    if from == "todo" && to == "done" {
        return Err(WireError::field_invalid(
            "column",
            "SKIP_DOING",
            "cards must pass through doing before done",
        ));
    }
    let has_assignee = assignee.as_deref().is_some_and(|a| !a.trim().is_empty());
    if to == "doing" && !has_assignee {
        return Err(WireError::field_invalid(
            "assignee",
            "ASSIGNEE_REQUIRED",
            "assign the card before moving it to doing",
        ));
    }
    if to == "doing" && doing_count >= DOING_WIP_LIMIT {
        return Err(WireError::field_invalid(
            "column",
            "WIP_LIMIT_REACHED",
            "doing column is at its 3-card WIP limit",
        ));
    }
    Ok(to)
}

/// Compute all valid target columns from the card's current state and current WIP count.
pub fn allowed_next_columns(
    current_column: &str,
    assignee: Option<String>,
    doing_count: u32,
) -> Vec<String> {
    ["todo", "doing", "done"]
        .into_iter()
        .filter(|target| {
            validate_card_move(current_column, target, assignee.clone(), doing_count).is_ok()
        })
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_wip_assignee_and_transitions() {
        assert_eq!(wip_remaining(1), 2);
        assert_eq!(wip_remaining(5), 0);

        let err = validate_new_card("Fix bug", "doing", None, 0).unwrap_err();
        assert_eq!(err.code(), "ASSIGNEE_REQUIRED");

        let err = validate_new_card("Fix bug", "doing", Some("ada".into()), 3).unwrap_err();
        assert_eq!(err.code(), "WIP_LIMIT_REACHED");

        let ok = validate_new_card("  Fix bug ", " DOING ", Some(" Ada_1 ".into()), 2).unwrap();
        assert_eq!(
            ok,
            ("Fix bug".into(), "doing".into(), Some("ada_1".into()))
        );

        let skip = validate_card_move("todo", "done", Some("ada".into()), 0).unwrap_err();
        assert_eq!(skip.code(), "SKIP_DOING");

        assert_eq!(
            allowed_next_columns("todo", None, 0),
            Vec::<String>::new()
        );
        assert_eq!(
            allowed_next_columns("todo", Some("ada".into()), 1),
            vec!["doing"]
        );
        assert_eq!(
            allowed_next_columns("doing", Some("ada".into()), 3),
            vec!["todo", "done"]
        );
    }
}
