/// Pure context passed into `validate_with` so time-based checks stay deterministic.
#[derive(Debug, Clone, Default)]
pub struct ValidationContext {
    /// Unix epoch milliseconds. Required by `timestamp_ms(after_now)` / `before_now`.
    pub now_ms: Option<i64>,
}

impl ValidationContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_now_ms(now_ms: i64) -> Self {
        Self {
            now_ms: Some(now_ms),
        }
    }
}
