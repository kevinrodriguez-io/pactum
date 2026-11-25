use serde::{Deserialize, Serialize};
use wire_annotations::{Validate, ValidationContext, WireModel};

#[derive(Debug, Clone, Serialize, Deserialize, WireModel)]
#[constraint(
    self.end_at_ms > self.start_at_ms,
    code = "INVALID_WINDOW",
    field = "end_at_ms",
    reason = "end time must be after start time"
)]
struct ScheduleReminder {
    start_at_ms: i64,
    end_at_ms: i64,
}

#[test]
fn constraint_passes() {
    let value = ScheduleReminder {
        start_at_ms: 1,
        end_at_ms: 2,
    };
    assert!(value.validate().is_ok());
}

#[test]
fn constraint_fails_with_code() {
    let value = ScheduleReminder {
        start_at_ms: 5,
        end_at_ms: 2,
    };
    let err = value.validate().unwrap_err();
    assert_eq!(err[0].code, "INVALID_WINDOW");
    assert_eq!(err[0].field, "end_at_ms");
}

#[test]
fn timestamp_after_now_uses_context() {
    #[derive(Debug, WireModel)]
    struct Event {
        #[check(timestamp_ms(after_now))]
        at_ms: i64,
    }

    let event = Event { at_ms: 100 };
    let err = event
        .validate_with(&ValidationContext::with_now_ms(200))
        .unwrap_err();
    assert_eq!(err[0].code, "TIMESTAMP_NOT_AFTER_NOW");

    assert!(event
        .validate_with(&ValidationContext::with_now_ms(50))
        .is_ok());
}
