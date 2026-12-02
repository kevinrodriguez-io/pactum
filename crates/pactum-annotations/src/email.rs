use crate::error::FieldIssue;

/// Structural email check: printable ASCII `local@domain` with a dotted domain and valid TLD.
pub fn check_email(field: &str, value: &str) -> Result<(), FieldIssue> {
    if value.is_empty() {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email is required",
        ));
    }
    if value.len() > 254 {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email is too long",
        ));
    }
    if !value.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email contains invalid characters",
        ));
    }
    let Some((local, domain)) = value.split_once('@') else {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email must contain @",
        ));
    };
    if domain.contains('@') {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email must contain a single @",
        ));
    }
    if local.is_empty()
        || local.len() > 64
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || local.bytes().any(|b| {
            matches!(
                b,
                b'<' | b'>' | b'(' | b')' | b',' | b';' | b':' | b'\\' | b'"' | b'[' | b']'
            )
        })
    {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email local part is invalid",
        ));
    }
    if domain.is_empty() || domain.len() > 253 || !domain.contains('.') {
        return Err(FieldIssue::new(
            field,
            "INVALID_EMAIL",
            "email domain is invalid",
        ));
    }
    let mut last_label = "";
    for label in domain.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(FieldIssue::new(
                field,
                "INVALID_EMAIL",
                "email domain is invalid",
            ));
        }
        last_label = label;
    }
    let valid_tld = last_label.len() >= 2
        && (last_label.bytes().all(|b| b.is_ascii_alphabetic())
            || (last_label.len() >= 6
                && last_label[..4].eq_ignore_ascii_case("xn--")
                && !last_label[4..].starts_with('-')));
    if !valid_tld {
        return Err(FieldIssue::new(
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
    fn accepts_valid_emails() {
        assert!(check_email("email", "a@b.co").is_ok());
        assert!(check_email("email", "user+tag@sub.example.com").is_ok());
        assert!(check_email("email", "user@xn--bcher-kva.example").is_ok());
        assert!(check_email("email", "user@example.xn--p1ai").is_ok());
    }

    #[test]
    fn rejects_invalid_emails() {
        assert!(check_email("email", "ab.co").is_err());
        assert!(check_email("email", "a@b@c.co").is_err());
        assert!(check_email("email", "a@<script>.com").is_err());
        assert!(check_email("email", " a@b.co").is_err());
        assert!(check_email("email", "a@b.co ").is_err());
        assert!(check_email("email", "a..b@example.com").is_err());
        assert!(check_email("email", ".a@example.com").is_err());
        assert!(check_email("email", "a@-example.com").is_err());
        assert!(check_email("email", "a@example-.com").is_err());
        assert!(check_email("email", "a@example.1").is_err());
        assert!(check_email("email", "\u{200B}@example.com").is_err());
        assert!(check_email("email", "admin\u{202E}moc.elpmaxe@evil.com").is_err());
        assert!(check_email("email", "a@b.xn---a").is_err());
        assert!(check_email("email", "a@b.xn--1").is_err());
    }
}
