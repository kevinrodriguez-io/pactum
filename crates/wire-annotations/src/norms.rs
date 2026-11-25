//! Built-in normalizers applied before validation.

pub fn trim(value: &mut String) {
    let trimmed = value.trim().to_string();
    *value = trimmed;
}

pub fn lowercase(value: &mut String) {
    *value = value.to_lowercase();
}

pub fn uppercase(value: &mut String) {
    *value = value.to_uppercase();
}

pub fn strip_whitespace(value: &mut String) {
    value.retain(|ch| !ch.is_whitespace());
}

pub fn clamp_i64(value: &mut i64, min: i64, max: i64) {
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
}

pub fn clamp_f64(value: &mut f64, min: f64, max: f64) {
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
}
