use serde::{Deserialize, Serialize};

use crate::error::{AsyncValidationError, FieldIssue};

/// Calendar date without a time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CivilDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl CivilDate {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Self, FieldIssue> {
        let date = Self { year, month, day };
        date.validate_field("date")?;
        Ok(date)
    }

    pub fn validate_field(&self, field: &str) -> Result<(), FieldIssue> {
        if !(1..=12).contains(&self.month) {
            return Err(FieldIssue::new(
                field,
                "INVALID_DATE",
                "month must be 1..=12",
            ));
        }
        let max_day = days_in_month(self.year, self.month);
        if self.day < 1 || self.day > max_day {
            return Err(FieldIssue::new(
                field,
                "INVALID_DATE",
                format!("day must be 1..={max_day}"),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Display for CivilDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl crate::traits::Normalize for CivilDate {
    fn normalize(&mut self) {}
}

impl crate::traits::Validate for CivilDate {
    fn validate_with(&self, _ctx: &crate::context::ValidationContext) -> Result<(), Vec<FieldIssue>> {
        self.validate_field("").map_err(|e| vec![e])
    }
}

impl<S> crate::traits::ScopedValidate<S> for CivilDate {
    fn validate_scoped_with(
        &self,
        ctx: &crate::context::ValidationContext,
    ) -> Result<(), Vec<FieldIssue>> {
        crate::traits::Validate::validate_with(self, ctx)
    }
}

#[cfg_attr(not(target_arch = "wasm32"), ::async_trait::async_trait)]
#[cfg_attr(target_arch = "wasm32", ::async_trait::async_trait(?Send))]
impl<R: ?Sized + Sync, S> crate::traits::AsyncValidate<R, S> for CivilDate {
    async fn validate_async_with(
        &self,
        ctx: &crate::context::ValidationContext,
        _resolver: &R,
    ) -> Result<(), AsyncValidationError> {
        crate::traits::Validate::validate_with(self, ctx).map_err(AsyncValidationError::Issues)
    }
}

const fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Parse `YYYY-MM-DD`.
pub fn check_ymd(field: &str, value: &str) -> Result<CivilDate, FieldIssue> {
    let bytes = value.as_bytes();
    if !value.is_ascii()
        || bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[0..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return Err(FieldIssue::new(
            field,
            "INVALID_DATE",
            "date must be YYYY-MM-DD",
        ));
    }
    let year: i32 = value[0..4]
        .parse()
        .map_err(|_| FieldIssue::new(field, "INVALID_DATE", "date must be YYYY-MM-DD"))?;
    let month: u32 = value[5..7]
        .parse()
        .map_err(|_| FieldIssue::new(field, "INVALID_DATE", "date must be YYYY-MM-DD"))?;
    let day: u32 = value[8..10]
        .parse()
        .map_err(|_| FieldIssue::new(field, "INVALID_DATE", "date must be YYYY-MM-DD"))?;
    let date = CivilDate { year, month, day };
    date.validate_field(field)?;
    Ok(date)
}

/// RFC 3339 timestamp: `YYYY-MM-DDTHH:MM:SS` + optional `.frac` + `Z` or `±HH:MM`.
pub fn check_rfc3339(field: &str, value: &str) -> Result<(), FieldIssue> {
    if !value.is_ascii() || value.len() < 20 {
        return Err(FieldIssue::new(
            field,
            "INVALID_DATE",
            "timestamp must be RFC 3339",
        ));
    }
    let bytes = value.as_bytes();
    let looks_like = bytes[4] == b'-'
        && bytes[7] == b'-'
        && (bytes[10] == b'T' || bytes[10] == b't')
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[11..13].iter().all(u8::is_ascii_digit)
        && bytes[14..16].iter().all(u8::is_ascii_digit)
        && bytes[17..19].iter().all(u8::is_ascii_digit);
    if !looks_like {
        return Err(FieldIssue::new(
            field,
            "INVALID_DATE",
            "timestamp must be RFC 3339",
        ));
    }
    let _date = check_ymd(field, &value[..10])?;
    let hour: u32 = value[11..13]
        .parse()
        .map_err(|_| FieldIssue::new(field, "INVALID_DATE", "timestamp must be RFC 3339"))?;
    let minute: u32 = value[14..16]
        .parse()
        .map_err(|_| FieldIssue::new(field, "INVALID_DATE", "timestamp must be RFC 3339"))?;
    let second: u32 = value[17..19]
        .parse()
        .map_err(|_| FieldIssue::new(field, "INVALID_DATE", "timestamp must be RFC 3339"))?;
    if hour > 23 || minute > 59 || second > 60 {
        return Err(FieldIssue::new(
            field,
            "INVALID_DATE",
            "timestamp time is out of range",
        ));
    }

    let mut rest = &value[19..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot
            .as_bytes()
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if digits == 0 {
            return Err(FieldIssue::new(
                field,
                "INVALID_DATE",
                "timestamp fractional seconds are invalid",
            ));
        }
        rest = &after_dot[digits..];
    }

    if rest == "Z" || rest == "z" {
        return Ok(());
    }
    let tz_bytes = rest.as_bytes();
    if tz_bytes.len() == 6
        && (tz_bytes[0] == b'+' || tz_bytes[0] == b'-')
        && tz_bytes[3] == b':'
        && tz_bytes[1..3].iter().all(u8::is_ascii_digit)
        && tz_bytes[4..6].iter().all(u8::is_ascii_digit)
    {
        let tz_h: u32 = rest[1..3].parse().map_err(|_| {
            FieldIssue::new(field, "INVALID_DATE", "timestamp offset is invalid")
        })?;
        let tz_m: u32 = rest[4..6].parse().map_err(|_| {
            FieldIssue::new(field, "INVALID_DATE", "timestamp offset is invalid")
        })?;
        if tz_h <= 23 && tz_m <= 59 {
            return Ok(());
        }
    }

    Err(FieldIssue::new(
        field,
        "INVALID_DATE",
        "timestamp must include Z or ±HH:MM offset",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_day_and_ordering() {
        let d1 = CivilDate::new(2024, 2, 29).unwrap();
        let d2 = CivilDate::new(2024, 3, 1).unwrap();
        assert!(d1 < d2);
        assert_eq!(d1.to_string(), "2024-02-29");
        assert!(CivilDate::new(2023, 2, 29).is_err());
    }

    #[test]
    fn rfc3339_strict_timezone() {
        assert!(check_rfc3339("when", "2024-01-02T03:04:05Z").is_ok());
        assert!(check_rfc3339("when", "2024-01-02T03:04:05.123456789012+02:00").is_ok());
        assert!(check_rfc3339("when", "2024-01-02T03:04:05").is_err());
        assert!(check_rfc3339("when", "2024-01-02T03:04:05Zgarbage").is_err());
        assert!(check_rfc3339("when", "2024-01-02T03:04:05+25:00").is_err());
    }

    #[test]
    fn rejects_non_ascii_signed_and_untrimmed_dates() {
        assert!(check_rfc3339("when", "2024-01-02T03:04:🔥Z").is_err());
        assert!(check_ymd("date", "+024-+1-+2").is_err());
        assert!(check_rfc3339("when", "2024-01-02T+1:+2:+3Z").is_err());
        assert!(check_rfc3339("when", "2024-01-02T03:04:05++1:00").is_err());
        assert!(check_rfc3339("when", " 2024-01-02T03:04:05Z").is_err());
        assert!(check_rfc3339("when", "2024-01-02T03:04:05Z ").is_err());
    }
}
