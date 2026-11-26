use crate::context::ValidationContext;
use crate::error::FieldViolation;
use crate::schema::ModelSchema;

/// Mutate a value into canonical form before checks.
pub trait Normalize {
    fn normalize(&mut self);
}

/// Run field rules and cross-field constraints.
pub trait Validate {
    fn validate(&self) -> Result<(), Vec<FieldViolation>> {
        self.validate_with(&ValidationContext::default())
    }

    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>>;
}

/// Emit static schema for the catalog and IDL.
pub trait DescribeModel {
    fn model_schema() -> ModelSchema;
}

impl Normalize for String {
    fn normalize(&mut self) {}
}

impl Validate for String {
    fn validate_with(&self, _ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        Ok(())
    }
}

impl Normalize for bool {
    fn normalize(&mut self) {}
}

impl Validate for bool {
    fn validate_with(&self, _ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        Ok(())
    }
}

impl Normalize for i64 {
    fn normalize(&mut self) {}
}

macro_rules! normalize_noop {
    ($($ty:ty),*) => {
        $(
            impl Normalize for $ty {
                fn normalize(&mut self) {}
            }
        )*
    };
}

normalize_noop!(i8, i16, i32, u8, u16, u32, u64);

impl Validate for i64 {
    fn validate_with(&self, _ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        Ok(())
    }
}

impl Normalize for f64 {
    fn normalize(&mut self) {}
}

impl Validate for f64 {
    fn validate_with(&self, _ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        Ok(())
    }
}

impl<T: Normalize> Normalize for Option<T> {
    fn normalize(&mut self) {
        if let Some(value) = self {
            value.normalize();
        }
    }
}

impl<T: Validate> Validate for Option<T> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        match self {
            Some(value) => value.validate_with(ctx),
            None => Ok(()),
        }
    }
}

impl<T: Normalize> Normalize for Vec<T> {
    fn normalize(&mut self) {
        for item in self {
            item.normalize();
        }
    }
}

impl<T: Validate> Validate for Vec<T> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        let mut violations = Vec::new();
        for (index, item) in self.iter().enumerate() {
            if let Err(inner) = item.validate_with(ctx) {
                for mut violation in inner {
                    violation.field = format!("[{index}].{}", violation.field);
                    violations.push(violation);
                }
            }
        }
        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}
