//! Built-in field checks called from generated `Validate` impls.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::Hash;

use crate::context::ValidationContext;
use crate::error::FieldIssue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LengthUnit {
    Chars,
    Bytes,
    Utf16,
}

impl LengthUnit {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "chars" => Some(Self::Chars),
            "bytes" => Some(Self::Bytes),
            "utf16" => Some(Self::Utf16),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chars => "chars",
            Self::Bytes => "bytes",
            Self::Utf16 => "utf16",
        }
    }

    fn bounded_len(self, value: &str, cap: Option<usize>) -> usize {
        match (self, cap) {
            (Self::Bytes, _) => value.len(),
            (Self::Chars, Some(limit)) => {
                if value.len() <= limit {
                    return value.chars().count();
                }
                value.chars().take(limit.saturating_add(1)).count()
            }
            (Self::Chars, None) => value.chars().count(),
            (Self::Utf16, Some(limit)) => {
                value.encode_utf16().take(limit.saturating_add(1)).count()
            }
            (Self::Utf16, None) => value.encode_utf16().count(),
        }
    }
}

pub fn string_len(
    field: &str,
    value: &str,
    min: Option<usize>,
    max: Option<usize>,
    unit: LengthUnit,
) -> Result<(), FieldIssue> {
    let cap = match (min, max) {
        (_, Some(max)) => Some(max),
        (Some(min), None) => Some(min.saturating_sub(1)),
        (None, None) => None,
    };
    let len = unit.bounded_len(value, cap);
    if let Some(min) = min {
        if len < min {
            return Err(FieldIssue::new(
                field,
                "STRING_TOO_SHORT",
                format!("must be at least {min} {}", unit.as_str()),
            ));
        }
    }
    if let Some(max) = max {
        if len > max {
            return Err(FieldIssue::new(
                field,
                "STRING_TOO_LONG",
                format!("must be at most {max} {}", unit.as_str()),
            ));
        }
    }
    Ok(())
}

pub fn non_empty(field: &str, value: &str) -> Result<(), FieldIssue> {
    if value.is_empty() {
        Err(FieldIssue::new(
            field,
            "STRING_EMPTY",
            "must not be empty",
        ))
    } else {
        Ok(())
    }
}

pub fn ascii(field: &str, value: &str) -> Result<(), FieldIssue> {
    if value.is_ascii() {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "STRING_NOT_ASCII",
            "must be ASCII",
        ))
    }
}

pub fn alphanumeric(field: &str, value: &str) -> Result<(), FieldIssue> {
    if value.bytes().all(|b| b.is_ascii_alphanumeric()) {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "STRING_NOT_ALPHANUMERIC",
            "must be alphanumeric",
        ))
    }
}

pub fn digits(field: &str, value: &str) -> Result<(), FieldIssue> {
    if value.bytes().all(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "STRING_NOT_DIGITS",
            "must be digits only",
        ))
    }
}

pub fn starts_with(field: &str, value: &str, prefix: &str) -> Result<(), FieldIssue> {
    if value.starts_with(prefix) {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "STRING_PREFIX",
            format!("must start with {prefix}"),
        ))
    }
}

pub fn ends_with(field: &str, value: &str, suffix: &str) -> Result<(), FieldIssue> {
    if value.ends_with(suffix) {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "STRING_SUFFIX",
            format!("must end with {suffix}"),
        ))
    }
}

pub fn one_of(field: &str, value: &str, allowed: &[&str]) -> Result<(), FieldIssue> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "STRING_ONE_OF",
            format!("must be one of {allowed:?}"),
        ))
    }
}

/// Type-aware numeric validation across integers and floating-point numbers.
pub trait NumericValue: Copy {
    fn check_bounds(
        self,
        field: &str,
        min: Option<f64>,
        max: Option<f64>,
        gt: Option<f64>,
        lt: Option<f64>,
        multiple_of: Option<i64>,
    ) -> Result<(), FieldIssue>;

    fn check_positive(self, field: &str) -> Result<(), FieldIssue>;
    fn check_non_negative(self, field: &str) -> Result<(), FieldIssue>;
    fn check_finite(self, field: &str) -> Result<(), FieldIssue>;
}

/// Exact comparison between an `i128` and an `f64` bound without lossy `i128 as f64` casts.
#[allow(clippy::cast_possible_truncation, clippy::float_cmp)]
pub(crate) fn cmp_i128_f64(value: i128, bound: f64) -> Option<Ordering> {
    const I128_MIN_F64: f64 = -170_141_183_460_469_231_731_687_303_715_884_105_728.0; // -2^127 (exact)
    const I128_UPPER_EXCL_F64: f64 = 170_141_183_460_469_231_731_687_303_715_884_105_728.0; // +2^127 (exact)
    if bound.is_nan() {
        return None;
    }
    if bound < I128_MIN_F64 {
        return Some(Ordering::Greater);
    }
    if bound >= I128_UPPER_EXCL_F64 {
        return Some(Ordering::Less);
    }
    let floor_f = bound.floor();
    let floor_i = floor_f as i128;
    if bound == floor_f {
        Some(value.cmp(&floor_i))
    } else if value <= floor_i {
        Some(Ordering::Less)
    } else {
        Some(Ordering::Greater)
    }
}

/// Exact comparison between a `u128` and an `f64` bound without lossy `u128 as f64` casts.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::float_cmp)]
pub(crate) fn cmp_u128_f64(value: u128, bound: f64) -> Option<Ordering> {
    const U128_UPPER_EXCL_F64: f64 = 340_282_366_920_938_463_463_374_607_431_768_211_456.0; // +2^128 (exact)
    if bound.is_nan() {
        return None;
    }
    if bound < 0.0 {
        return Some(Ordering::Greater);
    }
    if bound >= U128_UPPER_EXCL_F64 {
        return Some(Ordering::Less);
    }
    let floor_f = bound.floor();
    let floor_u = floor_f as u128;
    if bound == floor_f {
        Some(value.cmp(&floor_u))
    } else if value <= floor_u {
        Some(Ordering::Less)
    } else {
        Some(Ordering::Greater)
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn check_float_multiple_of(
    field: &str,
    val: f64,
    multiple_of: i64,
    eps: f64,
    max_tol: f64,
) -> Result<(), FieldIssue> {
    if multiple_of == 0 || !val.is_finite() {
        return Err(FieldIssue::new(
            field,
            "NUMBER_NOT_MULTIPLE",
            format!("must be a multiple of {multiple_of}"),
        ));
    }
    let m_i128 = i128::from(multiple_of).abs();
    if val == 0.0 {
        return Ok(());
    }
    // Above 2^53, `multiple_of as f64` loses integer precision; evaluate exact integer remainder.
    if m_i128 > (1_i128 << 53) {
        if val.fract() == 0.0
            && matches!(
                cmp_i128_f64(i128::MIN, val),
                Some(Ordering::Less | Ordering::Equal)
            )
            && matches!(
                cmp_i128_f64(i128::MAX, val),
                Some(Ordering::Greater | Ordering::Equal)
            )
            && (val as i128) % m_i128 == 0
        {
            return Ok(());
        }
        return Err(FieldIssue::new(
            field,
            "NUMBER_NOT_MULTIPLE",
            format!("must be a multiple of {multiple_of}"),
        ));
    }

    let abs_val = val.abs();
    let m_abs = (m_i128 as f64).abs();
    // IEEE-754 `%` (fmod) is exact for all finite floats when `m_abs` is exact.
    let rem = abs_val % m_abs;
    let dist = rem.min(m_abs - rem);
    let tol = (8.0 * eps * abs_val).min(max_tol);
    if dist <= tol {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "NUMBER_NOT_MULTIPLE",
            format!("must be a multiple of {multiple_of}"),
        ))
    }
}

macro_rules! impl_numeric_int {
    ($($ty:ty),*) => {
        $(
            impl NumericValue for $ty {
                fn check_bounds(
                    self,
                    field: &str,
                    min: Option<f64>,
                    max: Option<f64>,
                    gt: Option<f64>,
                    lt: Option<f64>,
                    multiple_of: Option<i64>,
                ) -> Result<(), FieldIssue> {
                    let val = self as i128;
                    if let Some(min) = min {
                        if !matches!(cmp_i128_f64(val, min), Some(Ordering::Equal | Ordering::Greater)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_TOO_SMALL",
                                format!("must be >= {min}"),
                            ));
                        }
                    }
                    if let Some(max) = max {
                        if !matches!(cmp_i128_f64(val, max), Some(Ordering::Equal | Ordering::Less)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_TOO_LARGE",
                                format!("must be <= {max}"),
                            ));
                        }
                    }
                    if let Some(gt) = gt {
                        if !matches!(cmp_i128_f64(val, gt), Some(Ordering::Greater)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_GT",
                                format!("must be > {gt}"),
                            ));
                        }
                    }
                    if let Some(lt) = lt {
                        if !matches!(cmp_i128_f64(val, lt), Some(Ordering::Less)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_LT",
                                format!("must be < {lt}"),
                            ));
                        }
                    }
                    if let Some(multiple_of) = multiple_of {
                        let m = i128::from(multiple_of);
                        if m == 0 || val % m != 0 {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_MULTIPLE",
                                format!("must be a multiple of {multiple_of}"),
                            ));
                        }
                    }
                    Ok(())
                }

                fn check_positive(self, field: &str) -> Result<(), FieldIssue> {
                    if self > 0 {
                        Ok(())
                    } else {
                        Err(FieldIssue::new(
                            field,
                            "NUMBER_NOT_POSITIVE",
                            "must be positive",
                        ))
                    }
                }

                fn check_non_negative(self, field: &str) -> Result<(), FieldIssue> {
                    if self >= 0 {
                        Ok(())
                    } else {
                        Err(FieldIssue::new(
                            field,
                            "NUMBER_NEGATIVE",
                            "must be non-negative",
                        ))
                    }
                }

                fn check_finite(self, _field: &str) -> Result<(), FieldIssue> {
                    Ok(())
                }
            }
        )*
    };
}

macro_rules! impl_numeric_uint {
    ($($ty:ty),*) => {
        $(
            impl NumericValue for $ty {
                fn check_bounds(
                    self,
                    field: &str,
                    min: Option<f64>,
                    max: Option<f64>,
                    gt: Option<f64>,
                    lt: Option<f64>,
                    multiple_of: Option<i64>,
                ) -> Result<(), FieldIssue> {
                    let val = self as u128;
                    if let Some(min) = min {
                        if !matches!(cmp_u128_f64(val, min), Some(Ordering::Equal | Ordering::Greater)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_TOO_SMALL",
                                format!("must be >= {min}"),
                            ));
                        }
                    }
                    if let Some(max) = max {
                        if !matches!(cmp_u128_f64(val, max), Some(Ordering::Equal | Ordering::Less)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_TOO_LARGE",
                                format!("must be <= {max}"),
                            ));
                        }
                    }
                    if let Some(gt) = gt {
                        if !matches!(cmp_u128_f64(val, gt), Some(Ordering::Greater)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_GT",
                                format!("must be > {gt}"),
                            ));
                        }
                    }
                    if let Some(lt) = lt {
                        if !matches!(cmp_u128_f64(val, lt), Some(Ordering::Less)) {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_LT",
                                format!("must be < {lt}"),
                            ));
                        }
                    }
                    if let Some(multiple_of) = multiple_of {
                        let Ok(m) = u128::try_from(multiple_of) else {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_MULTIPLE",
                                format!("must be a multiple of {multiple_of}"),
                            ));
                        };
                        if m == 0 || val % m != 0 {
                            return Err(FieldIssue::new(
                                field,
                                "NUMBER_NOT_MULTIPLE",
                                format!("must be a multiple of {multiple_of}"),
                            ));
                        }
                    }
                    Ok(())
                }

                fn check_positive(self, field: &str) -> Result<(), FieldIssue> {
                    if self > 0 {
                        Ok(())
                    } else {
                        Err(FieldIssue::new(
                            field,
                            "NUMBER_NOT_POSITIVE",
                            "must be positive",
                        ))
                    }
                }

                fn check_non_negative(self, _field: &str) -> Result<(), FieldIssue> {
                    Ok(())
                }

                fn check_finite(self, _field: &str) -> Result<(), FieldIssue> {
                    Ok(())
                }
            }
        )*
    };
}

impl_numeric_int!(i8, i16, i32, i64, i128, isize);
impl_numeric_uint!(u8, u16, u32, u64, u128, usize);

#[allow(clippy::cast_possible_truncation)]
fn cmp_f32_bound(value: f32, bound: f64) -> Option<Ordering> {
    if value.is_nan() || bound.is_nan() {
        return None;
    }
    if bound > f64::from(f32::MAX) {
        return Some(Ordering::Less);
    }
    if bound < f64::from(f32::MIN) {
        return Some(Ordering::Greater);
    }
    value.partial_cmp(&(bound as f32))
}

impl NumericValue for f32 {
    fn check_bounds(
        self,
        field: &str,
        min: Option<f64>,
        max: Option<f64>,
        gt: Option<f64>,
        lt: Option<f64>,
        multiple_of: Option<i64>,
    ) -> Result<(), FieldIssue> {
        if !self.is_finite() {
            return Err(FieldIssue::new(
                field,
                "NUMBER_NOT_FINITE",
                "must be finite",
            ));
        }
        if let Some(min) = min {
            if !matches!(cmp_f32_bound(self, min), Some(Ordering::Equal | Ordering::Greater)) {
                return Err(FieldIssue::new(
                    field,
                    "NUMBER_TOO_SMALL",
                    format!("must be >= {min}"),
                ));
            }
        }
        if let Some(max) = max {
            if !matches!(cmp_f32_bound(self, max), Some(Ordering::Equal | Ordering::Less)) {
                return Err(FieldIssue::new(
                    field,
                    "NUMBER_TOO_LARGE",
                    format!("must be <= {max}"),
                ));
            }
        }
        if let Some(gt) = gt {
            if !matches!(cmp_f32_bound(self, gt), Some(Ordering::Greater)) {
                return Err(FieldIssue::new(
                    field,
                    "NUMBER_NOT_GT",
                    format!("must be > {gt}"),
                ));
            }
        }
        if let Some(lt) = lt {
            if !matches!(cmp_f32_bound(self, lt), Some(Ordering::Less)) {
                return Err(FieldIssue::new(
                    field,
                    "NUMBER_NOT_LT",
                    format!("must be < {lt}"),
                ));
            }
        }
        if let Some(multiple_of) = multiple_of {
            check_float_multiple_of(
                field,
                f64::from(self),
                multiple_of,
                f64::from(f32::EPSILON),
                1e-5,
            )?;
        }
        Ok(())
    }

    fn check_positive(self, field: &str) -> Result<(), FieldIssue> {
        if self.is_finite() && self > 0.0 {
            Ok(())
        } else {
            Err(FieldIssue::new(
                field,
                "NUMBER_NOT_POSITIVE",
                "must be positive",
            ))
        }
    }

    fn check_non_negative(self, field: &str) -> Result<(), FieldIssue> {
        if self.is_finite() && self >= 0.0 {
            Ok(())
        } else {
            Err(FieldIssue::new(
                field,
                "NUMBER_NEGATIVE",
                "must be non-negative",
            ))
        }
    }

    fn check_finite(self, field: &str) -> Result<(), FieldIssue> {
        finite_f64(field, f64::from(self))
    }
}

impl NumericValue for f64 {
    fn check_bounds(
        self,
        field: &str,
        min: Option<f64>,
        max: Option<f64>,
        gt: Option<f64>,
        lt: Option<f64>,
        multiple_of: Option<i64>,
    ) -> Result<(), FieldIssue> {
        number_f64(field, self, min, max, gt, lt)?;
        if let Some(multiple_of) = multiple_of {
            check_float_multiple_of(field, self, multiple_of, f64::EPSILON, 1e-9)?;
        }
        Ok(())
    }

    fn check_positive(self, field: &str) -> Result<(), FieldIssue> {
        if self.is_finite() && self > 0.0 {
            Ok(())
        } else {
            Err(FieldIssue::new(
                field,
                "NUMBER_NOT_POSITIVE",
                "must be positive",
            ))
        }
    }

    fn check_non_negative(self, field: &str) -> Result<(), FieldIssue> {
        if self.is_finite() && self >= 0.0 {
            Ok(())
        } else {
            Err(FieldIssue::new(
                field,
                "NUMBER_NEGATIVE",
                "must be non-negative",
            ))
        }
    }

    fn check_finite(self, field: &str) -> Result<(), FieldIssue> {
        finite_f64(field, self)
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
) -> Result<(), FieldIssue> {
    if let Some(min) = min {
        if value < min {
            return Err(FieldIssue::new(
                field,
                "NUMBER_TOO_SMALL",
                format!("must be >= {min}"),
            ));
        }
    }
    if let Some(max) = max {
        if value > max {
            return Err(FieldIssue::new(
                field,
                "NUMBER_TOO_LARGE",
                format!("must be <= {max}"),
            ));
        }
    }
    if let Some(gt) = gt {
        if value <= gt {
            return Err(FieldIssue::new(
                field,
                "NUMBER_NOT_GT",
                format!("must be > {gt}"),
            ));
        }
    }
    if let Some(lt) = lt {
        if value >= lt {
            return Err(FieldIssue::new(
                field,
                "NUMBER_NOT_LT",
                format!("must be < {lt}"),
            ));
        }
    }
    if let Some(multiple_of) = multiple_of {
        let m = i128::from(multiple_of);
        if m == 0 || i128::from(value) % m != 0 {
            return Err(FieldIssue::new(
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
) -> Result<(), FieldIssue> {
    if !value.is_finite() {
        return Err(FieldIssue::new(
            field,
            "NUMBER_NOT_FINITE",
            "must be finite",
        ));
    }
    if let Some(min) = min {
        if !matches!(
            value.partial_cmp(&min),
            Some(Ordering::Equal | Ordering::Greater)
        ) {
            return Err(FieldIssue::new(
                field,
                "NUMBER_TOO_SMALL",
                format!("must be >= {min}"),
            ));
        }
    }
    if let Some(max) = max {
        if !matches!(
            value.partial_cmp(&max),
            Some(Ordering::Equal | Ordering::Less)
        ) {
            return Err(FieldIssue::new(
                field,
                "NUMBER_TOO_LARGE",
                format!("must be <= {max}"),
            ));
        }
    }
    if let Some(gt) = gt {
        if !matches!(value.partial_cmp(&gt), Some(Ordering::Greater)) {
            return Err(FieldIssue::new(
                field,
                "NUMBER_NOT_GT",
                format!("must be > {gt}"),
            ));
        }
    }
    if let Some(lt) = lt {
        if !matches!(value.partial_cmp(&lt), Some(Ordering::Less)) {
            return Err(FieldIssue::new(
                field,
                "NUMBER_NOT_LT",
                format!("must be < {lt}"),
            ));
        }
    }
    Ok(())
}

pub fn positive_i64(field: &str, value: i64) -> Result<(), FieldIssue> {
    value.check_positive(field)
}

pub fn non_negative_i64(field: &str, value: i64) -> Result<(), FieldIssue> {
    value.check_non_negative(field)
}

pub fn finite_f64(field: &str, value: f64) -> Result<(), FieldIssue> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(FieldIssue::new(
            field,
            "NUMBER_NOT_FINITE",
            "must be finite",
        ))
    }
}

pub fn bool_is_true(field: &str, value: bool) -> Result<(), FieldIssue> {
    if value {
        Ok(())
    } else {
        Err(FieldIssue::new(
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
) -> Result<(), FieldIssue> {
    let len = value.len();
    if let Some(min) = min {
        if len < min {
            return Err(FieldIssue::new(
                field,
                "LIST_TOO_SHORT",
                format!("must have at least {min} items"),
            ));
        }
    }
    if let Some(max) = max {
        if len > max {
            return Err(FieldIssue::new(
                field,
                "LIST_TOO_LONG",
                format!("must have at most {max} items"),
            ));
        }
    }
    Ok(())
}

pub fn list_unique<T: Eq + Hash>(field: &str, value: &[T]) -> Result<(), FieldIssue> {
    let mut seen = HashSet::with_capacity(value.len().min(4096));
    for item in value {
        if !seen.insert(item) {
            return Err(FieldIssue::new(
                field,
                "LIST_NOT_UNIQUE",
                "items must be unique",
            ));
        }
    }
    Ok(())
}

pub fn list_unique_strings(field: &str, value: &[String]) -> Result<(), FieldIssue> {
    list_unique(field, value)
}

pub fn timestamp_ms(
    field: &str,
    value: i64,
    min: Option<i64>,
    max: Option<i64>,
    after_now: bool,
    before_now: bool,
    ctx: &ValidationContext,
) -> Result<(), FieldIssue> {
    if let Some(min) = min {
        if value < min {
            return Err(FieldIssue::new(
                field,
                "TIMESTAMP_TOO_SMALL",
                format!("must be >= {min}"),
            ));
        }
    }
    if let Some(max) = max {
        if value > max {
            return Err(FieldIssue::new(
                field,
                "TIMESTAMP_TOO_LARGE",
                format!("must be <= {max}"),
            ));
        }
    }
    if after_now || before_now {
        let Some(now) = ctx.now_ms else {
            return Err(FieldIssue::new(
                field,
                "TIMESTAMP_NO_CONTEXT",
                "now_ms is required for relative timestamp checks",
            ));
        };
        if after_now && value <= now {
            return Err(FieldIssue::new(
                field,
                "TIMESTAMP_NOT_AFTER_NOW",
                "must be after now",
            ));
        }
        if before_now && value >= now {
            return Err(FieldIssue::new(
                field,
                "TIMESTAMP_NOT_BEFORE_NOW",
                "must be before now",
            ));
        }
    }
    Ok(())
}

#[must_use]
pub fn prefix_nested(parent: &str, issues: Vec<FieldIssue>) -> Vec<FieldIssue> {
    if parent.is_empty() {
        return issues;
    }
    issues
        .into_iter()
        .map(|mut issue| {
            if issue.field.is_empty() || issue.field == "body" {
                issue.field = parent.to_string();
            } else if issue.field.starts_with('[') {
                issue.field = format!("{parent}{}", issue.field);
            } else {
                issue.field = format!("{parent}.{}", issue.field);
            }
            issue
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::norms::ClampNum;

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn i64_bounds_above_2_pow_53_are_exact() {
        let two_53 = 1i64 << 53;
        let two_53_plus_1 = two_53 + 1;
        assert!(two_53_plus_1
            .check_bounds("v", None, None, Some(two_53 as f64), None, None)
            .is_ok());
        assert!(two_53
            .check_bounds("v", None, None, Some(two_53 as f64), None, None)
            .is_err());

        assert!(number_i64("v", i64::MAX, None, Some(i64::MAX - 1), None, None, None).is_err());
        assert!(number_i64("v", i64::MAX - 1, None, Some(i64::MAX - 1), None, None, None).is_ok());
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn float_multiple_of_exact_and_rejects_large_scale_false_positives() {
        assert!(9.999_999_999_999_998_f64
            .check_bounds("v", None, None, None, None, Some(10))
            .is_ok());
        assert!(10.5_f64
            .check_bounds("v", None, None, None, None, Some(10))
            .is_err());
        assert!(500.0_f64
            .check_bounds("v", None, None, None, None, Some(1_000_000_000_000))
            .is_err());
        assert!(((1_i64 << 54) as f64)
            .check_bounds("v", None, None, None, None, Some(10))
            .is_err());
        assert!((((1_i64 << 50) * 10) as f64)
            .check_bounds("v", None, None, None, None, Some(10))
            .is_ok());
    }

    #[test]
    fn f32_bounds_and_clamp_round_trip_cleanly() {
        assert!(0.3_f32
            .check_bounds("v", None, Some(0.3), None, None, None)
            .is_ok());
        assert!(0.3_f32
            .check_bounds("v", None, None, Some(0.3), None, None)
            .is_err());
        assert!(0.7_f32
            .check_bounds("v", Some(0.7), None, None, None, None)
            .is_ok());

        let mut x = 0.0_f32;
        x.clamp_in_place(0.7, 1.0);
        assert!(x
            .check_bounds("v", Some(0.7), Some(1.0), None, None, None)
            .is_ok());
    }
}
