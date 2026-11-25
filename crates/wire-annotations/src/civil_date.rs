use serde::{Deserialize, Serialize};

use crate::error::FieldViolation;

/// Calendar date without a time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CivilDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl CivilDate {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Self, FieldViolation> {
        let date = Self { year, month, day };
        date.validate_field("date")?;
        Ok(date)
    }

    pub fn validate_field(&self, field: &str) -> Result<(), FieldViolation> {
        if !(1..=12).contains(&self.month) {
            return Err(FieldViolation::new(
                field,
                "INVALID_DATE",
                "month must be 1..=12",
            ));
        }
        let max_day = days_in_month(self.year, self.month);
        if self.day < 1 || self.day > max_day {
            return Err(FieldViolation::new(
                field,
                "INVALID_DATE",
                format!("day must be 1..={max_day}"),
            ));
        }
        Ok(())
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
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
pub fn check_ymd(field: &str, value: &str) -> Result<CivilDate, FieldViolation> {
    let parts: Vec<&str> = value.split('-').collect();
    if parts.len() != 3 {
        return Err(FieldViolation::new(
            field,
            "INVALID_DATE",
            "date must be YYYY-MM-DD",
        ));
    }
    let year: i32 = parts[0].parse().map_err(|_| {
        FieldViolation::new(field, "INVALID_DATE", "date must be YYYY-MM-DD")
    })?;
    let month: u32 = parts[1].parse().map_err(|_| {
        FieldViolation::new(field, "INVALID_DATE", "date must be YYYY-MM-DD")
    })?;
    let day: u32 = parts[2].parse().map_err(|_| {
        FieldViolation::new(field, "INVALID_DATE", "date must be YYYY-MM-DD")
    })?;
    CivilDate::new(year, month, day).map_err(|mut err| {
        err.field = field.to_string();
        err
    })
}

/// Loose RFC 3339 shape check: `YYYY-MM-DDTHH:MM:SS` with optional fractional seconds and `Z` / offset.
pub fn check_rfc3339(field: &str, value: &str) -> Result<(), FieldViolation> {
    let value = value.trim();
    if value.len() < 19 {
        return Err(FieldViolation::new(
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
        && bytes[16] == b':';
    if !looks_like {
        return Err(FieldViolation::new(
            field,
            "INVALID_DATE",
            "timestamp must be RFC 3339",
        ));
    }
    let date = check_ymd(field, &value[..10])?;
    let hour: u32 = value[11..13].parse().map_err(|_| {
        FieldViolation::new(field, "INVALID_DATE", "timestamp must be RFC 3339")
    })?;
    let minute: u32 = value[14..16].parse().map_err(|_| {
        FieldViolation::new(field, "INVALID_DATE", "timestamp must be RFC 3339")
    })?;
    let second: u32 = value[17..19].parse().map_err(|_| {
        FieldViolation::new(field, "INVALID_DATE", "timestamp must be RFC 3339")
    })?;
    if hour > 23 || minute > 59 || second > 60 {
        return Err(FieldViolation::new(
            field,
            "INVALID_DATE",
            "timestamp time is out of range",
        ));
    }
    let _ = date;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_day() {
        assert!(CivilDate::new(2024, 2, 29).is_ok());
        assert!(CivilDate::new(2023, 2, 29).is_err());
    }

    #[test]
    fn rfc3339_z() {
        assert!(check_rfc3339("when", "2024-01-02T03:04:05Z").is_ok());
    }
}
