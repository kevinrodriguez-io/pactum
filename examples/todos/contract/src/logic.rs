//! Shared Todo business logic exported alongside the contract (outside `wire::contract!`).

use serde::{Deserialize, Serialize};
use wire::{check_ymd, export, validate_model, WireError, WireModel};

use crate::CreateTodoBody;

#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, WireModel)]
#[serde(rename_all = "camelCase")]
pub struct TodoUrgency {
    pub score: u8,
    pub label: String,
    pub is_overdue: bool,
}

/// Normalize and validate a draft todo in memory for live client-side form validation.
#[export]
pub fn validate_todo_draft(
    title: &str,
    priority: &str,
    due_date: Option<String>,
    notes: &str,
) -> Result<CreateTodoBody, WireError> {
    let normalized_due = due_date.filter(|d| !d.trim().is_empty());
    validate_model(CreateTodoBody {
        title: title.to_string(),
        priority: priority.to_string(),
        due_date: normalized_due,
        notes: notes.to_string(),
    })
}

/// Deterministically score a todo's urgency from priority, optional due date (`YYYY-MM-DD`),
/// current date (`YYYY-MM-DD`), and completion status.
#[export]
pub fn evaluate_todo_urgency(
    priority: &str,
    due_date: Option<String>,
    today_ymd: &str,
    completed: bool,
) -> Result<TodoUrgency, WireError> {
    let today = check_ymd("todayYmd", today_ymd.trim())
        .map_err(|err| WireError::from_issues(vec![err]))?;
    let priority_norm = priority.trim().to_ascii_lowercase();
    if !matches!(priority_norm.as_str(), "low" | "medium" | "high") {
        return Err(WireError::field_invalid(
            "priority",
            "INVALID_PRIORITY",
            "priority must be low, medium, or high",
        ));
    }

    let due = match due_date.filter(|d| !d.trim().is_empty()) {
        Some(raw) => Some(
            check_ymd("dueDate", raw.trim())
                .map_err(|err| WireError::from_issues(vec![err]))?,
        ),
        None => None,
    };

    if completed {
        return Ok(TodoUrgency {
            score: 0,
            label: "done".to_string(),
            is_overdue: false,
        });
    }

    if let Some(d) = due {
        let d_key = (d.year, d.month, d.day);
        let today_key = (today.year, today.month, today.day);
        if d_key < today_key {
            return Ok(TodoUrgency {
                score: 100,
                label: "overdue".to_string(),
                is_overdue: true,
            });
        }
        if d_key == today_key {
            return Ok(TodoUrgency {
                score: 90,
                label: "due-today".to_string(),
                is_overdue: false,
            });
        }
    }

    let (score, label) = match priority_norm.as_str() {
        "high" => (80, "high"),
        "medium" if due.is_some() => (50, "scheduled"),
        "medium" => (40, "normal"),
        _ => (20, "normal"),
    };
    Ok(TodoUrgency {
        score,
        label: label.to_string(),
        is_overdue: false,
    })
}
