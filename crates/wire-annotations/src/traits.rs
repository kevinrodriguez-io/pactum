use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;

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

/// Result types supported by arbitrary `#[check(with = ...)]` functions and closures.
pub trait CheckOutcome {
    fn into_violations(self, field: &str, code: &str, reason: &str) -> Vec<FieldViolation>;
}

impl CheckOutcome for bool {
    fn into_violations(self, field: &str, code: &str, reason: &str) -> Vec<FieldViolation> {
        if self {
            Vec::new()
        } else {
            vec![FieldViolation::new(field, code, reason)]
        }
    }
}

impl CheckOutcome for Result<(), &'static str> {
    fn into_violations(self, field: &str, code: &str, _reason: &str) -> Vec<FieldViolation> {
        match self {
            Ok(()) => Vec::new(),
            Err(msg) => vec![FieldViolation::new(field, code, msg)],
        }
    }
}

impl CheckOutcome for Result<(), String> {
    fn into_violations(self, field: &str, code: &str, _reason: &str) -> Vec<FieldViolation> {
        match self {
            Ok(()) => Vec::new(),
            Err(msg) => vec![FieldViolation::new(field, code, msg)],
        }
    }
}

impl CheckOutcome for Result<(), (&'static str, &'static str)> {
    fn into_violations(self, field: &str, _code: &str, _reason: &str) -> Vec<FieldViolation> {
        match self {
            Ok(()) => Vec::new(),
            Err((code, msg)) => vec![FieldViolation::new(field, code, msg)],
        }
    }
}

impl CheckOutcome for Result<(), (String, String)> {
    fn into_violations(self, field: &str, _code: &str, _reason: &str) -> Vec<FieldViolation> {
        match self {
            Ok(()) => Vec::new(),
            Err((code, msg)) => vec![FieldViolation::new(field, code, msg)],
        }
    }
}

impl CheckOutcome for Result<(), FieldViolation> {
    fn into_violations(self, field: &str, _code: &str, _reason: &str) -> Vec<FieldViolation> {
        match self {
            Ok(()) => Vec::new(),
            Err(mut v) => {
                if v.field.is_empty() {
                    v.field = field.to_string();
                }
                vec![v]
            }
        }
    }
}

impl CheckOutcome for Result<(), Vec<FieldViolation>> {
    fn into_violations(self, field: &str, _code: &str, _reason: &str) -> Vec<FieldViolation> {
        match self {
            Ok(()) => Vec::new(),
            Err(vs) => vs
                .into_iter()
                .map(|mut v| {
                    if v.field.is_empty() {
                        v.field = field.to_string();
                    }
                    v
                })
                .collect(),
        }
    }
}

macro_rules! impl_noop_model_traits {
    ($($ty:ty),*) => {
        $(
            impl Normalize for $ty {
                fn normalize(&mut self) {}
            }

            impl Validate for $ty {
                fn validate_with(&self, _ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
                    Ok(())
                }
            }
        )*
    };
}

impl_noop_model_traits!(
    String, bool, char, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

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

impl<T: Normalize> Normalize for Box<T> {
    fn normalize(&mut self) {
        (**self).normalize();
    }
}

impl<T: Validate> Validate for Box<T> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        (**self).validate_with(ctx)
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
                    if violation.field.is_empty() || violation.field == "body" {
                        violation.field = format!("[{index}]");
                    } else {
                        violation.field = format!("[{index}].{}", violation.field);
                    }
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

impl<T: Normalize> Normalize for BTreeSet<T> {
    fn normalize(&mut self) {}
}

impl<T: Validate> Validate for BTreeSet<T> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        let mut violations = Vec::new();
        for (index, item) in self.iter().enumerate() {
            if let Err(inner) = item.validate_with(ctx) {
                for mut violation in inner {
                    if violation.field.is_empty() || violation.field == "body" {
                        violation.field = format!("[{index}]");
                    } else {
                        violation.field = format!("[{index}].{}", violation.field);
                    }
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

impl<T: Normalize> Normalize for HashSet<T> {
    fn normalize(&mut self) {}
}

impl<T: Validate> Validate for HashSet<T> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        let mut violations = Vec::new();
        for (index, item) in self.iter().enumerate() {
            if let Err(inner) = item.validate_with(ctx) {
                for mut violation in inner {
                    if violation.field.is_empty() || violation.field == "body" {
                        violation.field = format!("[{index}]");
                    } else {
                        violation.field = format!("[{index}].{}", violation.field);
                    }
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

impl<K, V: Normalize> Normalize for BTreeMap<K, V> {
    fn normalize(&mut self) {
        for value in self.values_mut() {
            value.normalize();
        }
    }
}

impl<K: std::fmt::Display, V: Validate> Validate for BTreeMap<K, V> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        let mut violations = Vec::new();
        for (key, value) in self {
            if let Err(inner) = value.validate_with(ctx) {
                for mut violation in inner {
                    if violation.field.is_empty() || violation.field == "body" {
                        violation.field = key.to_string();
                    } else {
                        violation.field = format!("{key}.{}", violation.field);
                    }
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

impl<K: Eq + Hash, V: Normalize> Normalize for HashMap<K, V> {
    fn normalize(&mut self) {
        for value in self.values_mut() {
            value.normalize();
        }
    }
}

impl<K: std::fmt::Display + Eq + Hash, V: Validate> Validate for HashMap<K, V> {
    fn validate_with(&self, ctx: &ValidationContext) -> Result<(), Vec<FieldViolation>> {
        let mut violations = Vec::new();
        for (key, value) in self {
            if let Err(inner) = value.validate_with(ctx) {
                for mut violation in inner {
                    if violation.field.is_empty() || violation.field == "body" {
                        violation.field = key.to_string();
                    } else {
                        violation.field = format!("{key}.{}", violation.field);
                    }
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
