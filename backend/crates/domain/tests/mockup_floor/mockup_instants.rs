//! The day the mock-up shows, and the days before it.

use chrono::{DateTime, Datelike, Days, TimeZone, Utc, Weekday};

/// Monday 14 December 2026, midnight UTC.
pub fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 14, 0, 0, 0).unwrap()
}

/// The instant that many whole working days before `now` (which is a midnight).
pub fn working_days_before(working_day_count: u32) -> DateTime<Utc> {
    let mut day_start: DateTime<Utc> = now();
    let mut remaining_day_count: u32 = working_day_count;
    while remaining_day_count > 0 {
        day_start = day_start - Days::new(1);
        if !matches!(day_start.weekday(), Weekday::Sat | Weekday::Sun) {
            remaining_day_count -= 1;
        }
    }
    day_start
}
