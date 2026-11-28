use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use wire_annotations::{
    wire_rule, DescribeModel, Normalize, Validate, ValidationContext, WireModel,
};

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

#[test]
fn float_bounds_and_clamp_and_unsigned() {
    #[derive(Debug, WireModel)]
    struct Metrics {
        #[norm(clamp(min = 0.25, max = 1.5))]
        #[check(number(min = 0.25, max = 1.5))]
        weight: f64,
        #[check(number(min = 1, max = 5))]
        rating: u8,
        #[check(number(gt = 0))]
        big: u64,
    }

    let mut m = Metrics {
        weight: 0.1,
        rating: 6,
        big: u64::MAX,
    };
    m.normalize();
    assert!((m.weight - 0.25).abs() < f64::EPSILON);
    let errs = m.validate().unwrap_err();
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].field, "rating");
    assert_eq!(errs[0].code, "NUMBER_TOO_LARGE");

    let bad = Metrics {
        weight: 0.3,
        rating: 3,
        big: 1,
    };
    assert!(bad.validate().is_ok());
}

#[test]
fn serde_rename_propagates_to_violations_and_schema() {
    #[derive(Debug, Serialize, Deserialize, WireModel)]
    #[serde(rename_all = "camelCase")]
    struct TodoInput {
        #[check(string(min = 1))]
        due_date: String,
    }

    let bad = TodoInput {
        due_date: "".into(),
    };
    let errs = bad.validate().unwrap_err();
    assert_eq!(errs[0].field, "dueDate");
    assert_eq!(errs[0].code, "STRING_TOO_SHORT");

    let schema = TodoInput::model_schema();
    assert_eq!(schema.fields[0].name, "dueDate");
    assert_eq!(schema.fields[0].invariants[0].code, "STRING_TOO_SHORT");
}

mod rules {
    use wire_annotations::define_rule;

    define_rule! {
        pub rule handle: String => [
            norm(trim, lowercase),
            check(string(min = 2, max = 24), charset("a-z0-9_-")),
        ];

        pub rule public_handle: String => [
            rule(handle),
            check(not(one_of("admin", "root"))),
        ];
    }
}

fn collapse_spaces(s: &mut String) {
    *s = s.split_whitespace().collect::<Vec<_>>().join(" ");
}

fn no_double_dot(s: &str) -> bool {
    !s.contains("..")
}

#[wire_rule(code = "BAD_CODE")]
fn custom_code_rule(val: &mut String) -> Result<(), &'static str> {
    *val = val.trim().to_uppercase();
    if val.len() == 4 {
        Ok(())
    } else {
        Err("must be 4 chars")
    }
}

#[test]
fn composable_rules_combinators_and_arbitrary_fns() {
    #[derive(Debug, WireModel)]
    struct Profile {
        #[check(rule = rules::public_handle)]
        username: String,
        #[norm(with = collapse_spaces)]
        #[check(with(no_double_dot, code = "NO_DOTDOT", reason = "cannot contain .."))]
        bio: String,
        #[check(any(email, phone))]
        contact: String,
        #[check(list(min = 1, max = 3, unique), each(norm(trim, lowercase), check(slug)))]
        tags: Vec<String>,
        #[check(keys(slug), values(number(min = 0, max = 100)))]
        scores: BTreeMap<String, i64>,
        #[check(rule = custom_code_rule)]
        code: String,
        #[check(uuid)]
        id: String,
        #[check(https_url)]
        site: String,
    }

    assert_eq!(rules::handle::parse("  Ada_99 ".into()).unwrap(), "ada_99");
    assert!(rules::public_handle::parse("Admin".into()).is_err());

    let mut scores = BTreeMap::new();
    scores.insert("valid-key".to_string(), 95);

    let mut p = Profile {
        username: "  Ada_1  ".into(),
        bio: "hello   world".into(),
        contact: "+14155552671".into(),
        tags: vec![" Rust ".into(), "rust".into()],
        scores,
        code: " abcd ".into(),
        id: "550e8400-e29b-41d4-a716-446655440000".into(),
        site: "https://example.com".into(),
    };
    p.normalize();
    assert_eq!(p.username, "ada_1");
    assert_eq!(p.bio, "hello world");
    assert_eq!(p.code, "ABCD");
    // `each` normalizes before `list(unique)` detects duplicate `"rust"`!
    let errs = p.validate().unwrap_err();
    assert!(errs.iter().any(|e| e.field == "tags" && e.code == "LIST_NOT_UNIQUE"));

    let schema = Profile::model_schema();
    let code_field = schema.fields.iter().find(|f| f.name == "code").unwrap();
    assert_eq!(code_field.invariants[0].code, "BAD_CODE");
    let username_field = schema.fields.iter().find(|f| f.name == "username").unwrap();
    assert!(username_field.normalizers.contains(&"trim".to_string()));
    assert!(username_field
        .invariants
        .iter()
        .any(|i| i.code == "STRING_TOO_SHORT"));
}

#[test]
fn enum_variant_constraint_and_custom_closure() {
    #[derive(Debug, WireModel)]
    enum Cmd {
        #[constraint(
            self.max_val >= self.min_val,
            code = "BAD_RANGE",
            field = "max_val",
            reason = "max must be >= min"
        )]
        Range {
            min_val: i64,
            max_val: i64,
            #[check(with(|v: &i64| *v % 2 == 0, code = "ODD", reason = "must be even"))]
            step: i64,
        },
    }

    let c = Cmd::Range {
        min_val: 10,
        max_val: 5,
        step: 3,
    };
    let errs = c.validate().unwrap_err();
    assert!(errs.iter().any(|e| e.code == "ODD"));
    assert!(errs.iter().any(|e| e.code == "BAD_RANGE"));
}
