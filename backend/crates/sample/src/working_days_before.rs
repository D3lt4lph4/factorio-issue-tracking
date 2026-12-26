use chrono::{DateTime, Datelike, Days, Utc, Weekday};

/// The instant `working_day_count` working days (Monday to Friday) before `now`.
pub(crate) fn working_days_before(now: DateTime<Utc>, working_day_count: u32) -> DateTime<Utc> {
    let mut instant: DateTime<Utc> = now;
    let mut remaining_working_day_count: u32 = working_day_count;
    while remaining_working_day_count > 0 {
        instant = instant - Days::new(1);
        if !matches!(instant.weekday(), Weekday::Sat | Weekday::Sun) {
            remaining_working_day_count -= 1;
        }
    }
    instant
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn weekends_do_not_count() {
        // Monday 14 December 2026: one working day before is Friday 11.
        let monday: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 14, 9, 0, 0).unwrap();
        assert_eq!(
            working_days_before(monday, 1),
            Utc.with_ymd_and_hms(2026, 12, 11, 9, 0, 0).unwrap()
        );
        assert_eq!(working_days_before(monday, 0), monday);
    }
}
