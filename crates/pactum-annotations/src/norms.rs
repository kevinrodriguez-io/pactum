//! Built-in normalizers applied before validation.

use std::cmp::Ordering;

use crate::checks::{cmp_i128_f64, cmp_u128_f64};

pub fn trim(value: &mut String) {
    let end = value.trim_end().len();
    if end < value.len() {
        value.truncate(end);
    }
    let start = value.len() - value.trim_start().len();
    if start > 0 {
        value.drain(..start);
    }
}

pub fn lowercase(value: &mut String) {
    if value.is_ascii() {
        if value.bytes().any(|b| b.is_ascii_uppercase()) {
            value.make_ascii_lowercase();
        }
    } else if value.chars().any(char::is_uppercase) {
        *value = value.to_lowercase();
    }
}

pub fn uppercase(value: &mut String) {
    if value.is_ascii() {
        if value.bytes().any(|b| b.is_ascii_lowercase()) {
            value.make_ascii_uppercase();
        }
    } else if value.chars().any(char::is_lowercase) {
        *value = value.to_uppercase();
    }
}

pub fn strip_whitespace(value: &mut String) {
    value.retain(|ch| !ch.is_whitespace());
}

pub fn clamp_i64(value: &mut i64, min: i64, max: i64) {
    if min > max {
        return;
    }
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
}

pub fn clamp_f64(value: &mut f64, min: f64, max: f64) {
    if value.is_nan() || min.is_nan() || max.is_nan() || min > max {
        return;
    }
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
}

/// Type-aware clamp supporting signed/unsigned integers and floats against `f64` bounds
/// without integer saturation, precision loss, or `NaN` corruption.
pub trait ClampNum {
    fn clamp_in_place(&mut self, min: f64, max: f64);
}

macro_rules! impl_clamp_int {
    ($($ty:ty),*) => {
        $(
            impl ClampNum for $ty {
                #[allow(clippy::cast_possible_truncation)]
                fn clamp_in_place(&mut self, min: f64, max: f64) {
                    if min.is_nan() || max.is_nan() || min > max {
                        return;
                    }
                    let ty_min = <$ty>::MIN as i128;
                    let ty_max = <$ty>::MAX as i128;
                    if min.is_finite()
                        && matches!(cmp_i128_f64(*self as i128, min), Some(Ordering::Less))
                    {
                        let lo = min.ceil();
                        if matches!(cmp_i128_f64(ty_max, lo), Some(Ordering::Less | Ordering::Equal)) {
                            *self = <$ty>::MAX;
                        } else if matches!(cmp_i128_f64(ty_min, lo), Some(Ordering::Greater | Ordering::Equal)) {
                            *self = <$ty>::MIN;
                        } else {
                            *self = lo as $ty;
                        }
                    }
                    if max.is_finite()
                        && matches!(cmp_i128_f64(*self as i128, max), Some(Ordering::Greater))
                    {
                        let hi = max.floor();
                        if matches!(cmp_i128_f64(ty_min, hi), Some(Ordering::Greater | Ordering::Equal)) {
                            *self = <$ty>::MIN;
                        } else if matches!(cmp_i128_f64(ty_max, hi), Some(Ordering::Less | Ordering::Equal)) {
                            *self = <$ty>::MAX;
                        } else {
                            *self = hi as $ty;
                        }
                    }
                }
            }
        )*
    };
}

macro_rules! impl_clamp_uint {
    ($($ty:ty),*) => {
        $(
            impl ClampNum for $ty {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                fn clamp_in_place(&mut self, min: f64, max: f64) {
                    if min.is_nan() || max.is_nan() || min > max {
                        return;
                    }
                    let ty_max = <$ty>::MAX as u128;
                    if min.is_finite()
                        && matches!(cmp_u128_f64(*self as u128, min), Some(Ordering::Less))
                    {
                        let lo = min.ceil();
                        if lo <= 0.0 {
                            *self = 0;
                        } else if matches!(cmp_u128_f64(ty_max, lo), Some(Ordering::Less | Ordering::Equal)) {
                            *self = <$ty>::MAX;
                        } else {
                            *self = lo as $ty;
                        }
                    }
                    if max.is_finite()
                        && matches!(cmp_u128_f64(*self as u128, max), Some(Ordering::Greater))
                    {
                        let hi = max.floor();
                        if hi <= 0.0 {
                            *self = 0;
                        } else if matches!(cmp_u128_f64(ty_max, hi), Some(Ordering::Less | Ordering::Equal)) {
                            *self = <$ty>::MAX;
                        } else {
                            *self = hi as $ty;
                        }
                    }
                }
            }
        )*
    };
}

impl_clamp_int!(i8, i16, i32, i64, i128, isize);
impl_clamp_uint!(u8, u16, u32, u64, u128, usize);

impl ClampNum for f32 {
    #[allow(clippy::cast_possible_truncation)]
    fn clamp_in_place(&mut self, min: f64, max: f64) {
        if self.is_nan() || min.is_nan() || max.is_nan() || min > max {
            return;
        }
        let f32_min = f64::from(f32::MIN);
        let f32_max = f64::from(f32::MAX);
        if min.is_finite() {
            let lo = if min > f32_max {
                f32::MAX
            } else if min < f32_min {
                f32::MIN
            } else {
                min as f32
            };
            if *self < lo {
                *self = lo;
            }
        }
        if max.is_finite() {
            let hi = if max < f32_min {
                f32::MIN
            } else if max > f32_max {
                f32::MAX
            } else {
                max as f32
            };
            if *self > hi {
                *self = hi;
            }
        }
    }
}

impl ClampNum for f64 {
    fn clamp_in_place(&mut self, min: f64, max: f64) {
        clamp_f64(self, min, max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_extremes_and_ignores_nan() {
        let mut x = i64::MAX;
        x.clamp_in_place(0.0, i64::MAX as f64);
        assert_eq!(x, i64::MAX);

        let mut u = u64::MAX;
        u.clamp_in_place(0.0, u64::MAX as f64);
        assert_eq!(u, u64::MAX);

        let mut u128_v = u128::MAX;
        u128_v.clamp_in_place(0.0, u128::MAX as f64);
        assert_eq!(u128_v, u128::MAX);

        let mut y = 42i64;
        y.clamp_in_place(f64::NAN, 100.0);
        assert_eq!(y, 42);

        let mut z = 15i32;
        z.clamp_in_place(0.2, 10.8);
        assert_eq!(z, 10);

        let mut low = -5i32;
        low.clamp_in_place(0.2, 10.8);
        assert_eq!(low, 1);

        let mut inf = f64::INFINITY;
        inf.clamp_in_place(0.0, 100.0);
        assert_eq!(inf, 100.0);

        let mut f = 1.0_f32;
        f.clamp_in_place(0.0, 1e100);
        assert_eq!(f, 1.0_f32);
    }

    #[test]
    fn trim_and_case_normalizers_preserve_capacity() {
        let mut s = String::with_capacity(64);
        s.push_str("  hello WORLD  ");
        let ptr = s.as_ptr();
        trim(&mut s);
        lowercase(&mut s);
        assert_eq!(s, "hello world");
        assert_eq!(s.as_ptr(), ptr);
    }
}
