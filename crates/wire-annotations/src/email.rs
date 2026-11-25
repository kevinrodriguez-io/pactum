use crate::error::FieldViolation;

/// Structural email check: local@domain with a dotted domain and no control characters.
pub fn check_email(field: &str, value: &str) -> Result<(), FieldViolation> {
    let value = value.trim();
    if value.is_empty() {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email is required",
        ));
    }
    if value.len() > 254 {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email is too long",
        ));
    }
    if value.chars().any(|ch| ch.is_control() || ch.is_whitespace()) {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email contains invalid characters",
        ));
    }
    let Some((local, domain)) = value.split_once('@') else {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email must contain @",
        ));
    };
    if local.is_empty() || local.len() > 64 {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email local part is invalid",
        ));
    }
    if domain.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.')
    {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email domain is invalid",
        ));
    }
    if domain.split('.').any(|label| label.is_empty()) {
        return Err(FieldViolation::new(
            field,
            "INVALID_EMAIL",
            "email domain is invalid",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_simple_email() {
        assert!(check_email("email", "a@b.co").is_ok());
    }

    #[test]
    fn rejects_missing_at() {
        assert!(check_email("email", "ab.co").is_err());
    }
}
