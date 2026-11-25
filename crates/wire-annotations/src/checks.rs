//! Built-in field checks called from generated `Validate` impls.

use std::collections::HashSet;

use crate::context::ValidationContext;
use crate::error::FieldViolation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthUnit {
    Chars,
    Bytes,
    Utf16,
}

impl LengthUnit {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "chars" => Some(Self::Chars),
            "bytes" => Some(Self::Bytes),
            "utf16" => Some(Self::Utf16),
            _ => None,
        }
    }

    fn len(self, value: &str) -> usize {
        match self {
            Self::Chars => value.chars().count(),
            Self::Bytes => value.len(),
            Self::Utf16 => value.encode_utf16().count(),
        }
    }
}

pub fn string_len(
    field: &str,
    value: &str,
    min: Option<usize>,
    max: Option<usize>,
    unit: LengthUnit,
) -> Result<(), FieldViolation> {
    let len = unit.len(value);
    if let Some(min) = min {
        if len < min {
            return Err(FieldViolation::new(
                field,
                "STRING_TOO_SHORT",
                format!("must be at least {min} {unit:?}"),
            ));
        }
    }
    if let Some(max) = max {
        if len > max {
            return Err(FieldViolation::new(
                field,
                "STRING_TOO_LONG",
                format!("must be at most {max} {unit:?}"),
            ));
        }
    }
    Ok(())
}

pub fn non_empty(field: &str, value: &str) -> Result<(), FieldViolation> {
    if value.is_empty() {
        Err(FieldViolation::new(
            field,
            "STRING_EMPTY",
            "must not be empty",
        ))
    } else {
        Ok(())
    }
}

pub fn ascii(field: &str, value: &str) -> Result<(), FieldViolation> {
    if value.is_ascii() {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "STRING_NOT_ASCII",
            "must be ASCII",
        ))
    }
}

pub fn alphanumeric(field: &str, value: &str) -> Result<(), FieldViolation> {
    if value.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "STRING_NOT_ALPHANUMERIC",
            "must be alphanumeric",
        ))
    }
}

pub fn digits(field: &str, value: &str) -> Result<(), FieldViolation> {
    if value.bytes().all(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "STRING_NOT_DIGITS",
            "must be digits only",
        ))
    }
}

pub fn starts_with(field: &str, value: &str, prefix: &str) -> Result<(), FieldViolation> {
    if value.starts_with(prefix) {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "STRING_PREFIX",
            format!("must start with {prefix}"),
        ))
    }
}

pub fn ends_with(field: &str, value: &str, suffix: &str) -> Result<(), FieldViolation> {
    if value.ends_with(suffix) {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "STRING_SUFFIX",
            format!("must end with {suffix}"),
        ))
    }
}

pub fn one_of(field: &str, value: &str, allowed: &[&str]) -> Result<(), FieldViolation> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "STRING_ONE_OF",
            format!("must be one of {allowed:?}"),
        ))
    }
}

pub fn number_i64(
    field: &str,
    value: i64,
    min: Option<i64>,
    max: Option<i64>,
    gt: Option<i64>,
    lt: Option<i64>,
    multiple_of: Option<i64>,
) -> Result<(), FieldViolation> {
    if let Some(min) = min {
        if value < min {
            return Err(FieldViolation::new(
                field,
                "NUMBER_TOO_SMALL",
                format!("must be >= {min}"),
            ));
        }
    }
    if let Some(max) = max {
        if value > max {
            return Err(FieldViolation::new(
                field,
                "NUMBER_TOO_LARGE",
                format!("must be <= {max}"),
            ));
        }
    }
    if let Some(gt) = gt {
        if value <= gt {
            return Err(FieldViolation::new(
                field,
                "NUMBER_NOT_GT",
                format!("must be > {gt}"),
            ));
        }
    }
    if let Some(lt) = lt {
        if value >= lt {
            return Err(FieldViolation::new(
                field,
                "NUMBER_NOT_LT",
                format!("must be < {lt}"),
            ));
        }
    }
    if let Some(multiple_of) = multiple_of {
        if multiple_of == 0 || value % multiple_of != 0 {
            return Err(FieldViolation::new(
                field,
                "NUMBER_NOT_MULTIPLE",
                format!("must be a multiple of {multiple_of}"),
            ));
        }
    }
    Ok(())
}

pub fn number_f64(
    field: &str,
    value: f64,
    min: Option<f64>,
    max: Option<f64>,
    gt: Option<f64>,
    lt: Option<f64>,
) -> Result<(), FieldViolation> {
    if !value.is_finite() {
        return Err(FieldViolation::new(
            field,
            "NUMBER_NOT_FINITE",
            "must be finite",
        ));
    }
    if let Some(min) = min {
        if value < min {
            return Err(FieldViolation::new(
                field,
                "NUMBER_TOO_SMALL",
                format!("must be >= {min}"),
            ));
        }
    }
    if let Some(max) = max {
        if value > max {
            return Err(FieldViolation::new(
                field,
                "NUMBER_TOO_LARGE",
                format!("must be <= {max}"),
            ));
        }
    }
    if let Some(gt) = gt {
        if value <= gt {
            return Err(FieldViolation::new(
                field,
                "NUMBER_NOT_GT",
                format!("must be > {gt}"),
            ));
        }
    }
    if let Some(lt) = lt {
        if value >= lt {
            return Err(FieldViolation::new(
                field,
                "NUMBER_NOT_LT",
                format!("must be < {lt}"),
            ));
        }
    }
    Ok(())
}

pub fn positive_i64(field: &str, value: i64) -> Result<(), FieldViolation> {
    if value > 0 {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "NUMBER_NOT_POSITIVE",
            "must be positive",
        ))
    }
}

pub fn non_negative_i64(field: &str, value: i64) -> Result<(), FieldViolation> {
    if value >= 0 {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "NUMBER_NEGATIVE",
            "must be non-negative",
        ))
    }
}

pub fn finite_f64(field: &str, value: f64) -> Result<(), FieldViolation> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "NUMBER_NOT_FINITE",
            "must be finite",
        ))
    }
}

pub fn bool_is_true(field: &str, value: bool) -> Result<(), FieldViolation> {
    if value {
        Ok(())
    } else {
        Err(FieldViolation::new(
            field,
            "BOOL_NOT_TRUE",
            "must be true",
        ))
    }
}

pub fn list_len<T>(
    field: &str,
    value: &[T],
    min: Option<usize>,
    max: Option<usize>,
) -> Result<(), FieldViolation> {
    let len = value.len();
    if let Some(min) = min {
        if len < min {
            return Err(FieldViolation::new(
                field,
                "LIST_TOO_SHORT",
                format!("must have at least {min} items"),
            ));
        }
    }
    if let Some(max) = max {
        if len > max {
            return Err(FieldViolation::new(
                field,
                "LIST_TOO_LONG",
                format!("must have at most {max} items"),
            ));
        }
    }
    Ok(())
}

pub fn list_unique_strings(field: &str, value: &[String]) -> Result<(), FieldViolation> {
    let mut seen = HashSet::with_capacity(value.len());
    for item in value {
        if !seen.insert(item.as_str()) {
            return Err(FieldViolation::new(
                field,
                "LIST_NOT_UNIQUE",
                "items must be unique",
            ));
        }
    }
    Ok(())
}

pub fn timestamp_ms(
    field: &str,
    value: i64,
    min: Option<i64>,
    max: Option<i64>,
    after_now: bool,
    before_now: bool,
    ctx: &ValidationContext,
) -> Result<(), FieldViolation> {
    if let Some(min) = min {
        if value < min {
            return Err(FieldViolation::new(
                field,
                "TIMESTAMP_TOO_SMALL",
                format!("must be >= {min}"),
            ));
        }
    }
    if let Some(max) = max {
        if value > max {
            return Err(FieldViolation::new(
                field,
                "TIMESTAMP_TOO_LARGE",
                format!("must be <= {max}"),
            ));
        }
    }
    if after_now || before_now {
        let Some(now) = ctx.now_ms else {
            return Err(FieldViolation::new(
                field,
                "TIMESTAMP_NO_CONTEXT",
                "now_ms is required for relative timestamp checks",
            ));
        };
        if after_now && value <= now {
            return Err(FieldViolation::new(
                field,
                "TIMESTAMP_NOT_AFTER_NOW",
                "must be after now",
            ));
        }
        if before_now && value >= now {
            return Err(FieldViolation::new(
                field,
                "TIMESTAMP_NOT_BEFORE_NOW",
                "must be before now",
            ));
        }
    }
    Ok(())
}

pub fn prefix_nested(
    parent: &str,
    violations: Vec<FieldViolation>,
) -> Vec<FieldViolation> {
    violations
        .into_iter()
        .map(|mut violation| {
            if violation.field.is_empty() || violation.field == "body" {
                violation.field = parent.to_string();
            } else {
                violation.field = format!("{parent}.{}", violation.field);
            }
            violation
        })
        .collect()
}
