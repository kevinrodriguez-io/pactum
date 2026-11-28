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

/// Type-aware clamp supporting signed/unsigned integers and floats without lossy casts.
pub trait ClampNum {
    fn clamp_in_place(&mut self, min: f64, max: f64);
}

macro_rules! impl_clamp_int {
    ($($ty:ty),*) => {
        $(
            impl ClampNum for $ty {
                fn clamp_in_place(&mut self, min: f64, max: f64) {
                    let lo = min.ceil().clamp(<$ty>::MIN as f64, <$ty>::MAX as f64) as $ty;
                    let hi = max.floor().clamp(<$ty>::MIN as f64, <$ty>::MAX as f64) as $ty;
                    if *self < lo {
                        *self = lo;
                    } else if *self > hi {
                        *self = hi;
                    }
                }
            }
        )*
    };
}

impl_clamp_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

impl ClampNum for f32 {
    fn clamp_in_place(&mut self, min: f64, max: f64) {
        if !self.is_finite() {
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
        if !self.is_finite() {
            return;
        }
        clamp_f64(self, min, max);
    }
}
