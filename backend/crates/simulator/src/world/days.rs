use chrono::Duration;

const SECONDS_PER_DAY: f64 = 86_400.0;

/// A length of time given in (fractional) days.
pub fn days(day_count: f64) -> Duration {
    Duration::seconds((day_count * SECONDS_PER_DAY) as i64)
}
