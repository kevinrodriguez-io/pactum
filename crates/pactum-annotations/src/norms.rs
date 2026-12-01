//! Built-in normalizers applied before validation.

use std::cmp::Ordering;

use crate::checks::{cmp_i128_f64, cmp_u128_f64};

pub fn trim(value: &mut String) {
    let trimmed = value.trim();
    if trimmed.len() != value.len() {
        *value = trimmed.to_string();
    }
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

/// Type-aware clamp supporting signed/unsigned integers and floats against `f64` bounds
/// without integer saturation or `NaN` corruption.
pub trait ClampNum {
    fn clamp_in_place(&mut self, min: f64, max: f64);
}

macro_rules! impl_clamp_int {
    ($($ty:ty),*) => {
        $(
            impl ClampNum for $ty {
                fn clamp_in_place(&mut self, min: f64, max: f64) {
                    if min.is_nan() || max.is_nan() || min > max {
                        return;
                    }
                    if min.is_finite()
                        && matches!(cmp_i128_f64(*self as i128, min), Some(Ordering::Less))
                    {
                        let lo = min.ceil();
                        if lo >= (<$ty>::MAX as f64) {
                            *self = <$ty>::MAX;
                        } else if lo <= (<$ty>::MIN as f64) {
                            *self = <$ty>::MIN;
                        } else {
                            *self = lo as $ty;
                        }
                    }
                    if max.is_finite()
                        && matches!(cmp_i128_f64(*self as i128, max), Some(Ordering::Greater))
                    {
                        let hi = max.floor();
                        if hi <= (<$ty>::MIN as f64) {
                            *self = <$ty>::MIN;
                        } else if hi >= (<$ty>::MAX as f64) {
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
                fn clamp_in_place(&mut self, min: f64, max: f64) {
                    if min.is_nan() || max.is_nan() || min > max {
                        return;
                    }
                    if min.is_finite()
                        && matches!(cmp_u128_f64(*self as u128, min), Some(Ordering::Less))
                    {
                        let lo = min.ceil();
                        if lo >= (<$ty>::MAX as f64) {
                            *self = <$ty>::MAX;
                        } else if lo <= 0.0 {
                            *self = 0;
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
                        } else if hi >= (<$ty>::MAX as f64) {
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
    fn clamp_in_place(&mut self, min: f64, max: f64) {
        if !self.is_finite() || min.is_nan() || max.is_nan() || min > max {
            return;
        }
        let lo = min as f32;
        let hi = max as f32;
        if *self < lo {
            *self = lo;
        } else if *self > hi {
            *self = hi;
        }
    }
}

impl ClampNum for f64 {
    fn clamp_in_place(&mut self, min: f64, max: f64) {
        if !self.is_finite() || min.is_nan() || max.is_nan() || min > max {
            return;
        }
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

        let mut y = 42i64;
        y.clamp_in_place(f64::NAN, 100.0);
        assert_eq!(y, 42);

        let mut z = 15i32;
        z.clamp_in_place(0.2, 10.8);
        assert_eq!(z, 10);

        let mut low = -5i32;
        low.clamp_in_place(0.2, 10.8);
        assert_eq!(low, 1);
    }
}
