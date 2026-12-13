use chrono::Duration;

/// A length of time given in (fractional) days.
pub fn days(count: f64) -> Duration {
    Duration::seconds((count * 86_400.0) as i64)
}
