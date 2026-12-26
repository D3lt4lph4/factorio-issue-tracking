//! Elapsed time in working days (Monday to Friday, UTC): calendar time with weekend time removed, fractional.

use chrono::{DateTime, Datelike, Days, NaiveDate, Utc, Weekday};

const SECONDS_PER_DAY: f64 = 86_400.0;

/// Working days between two instants; zero when `to` is not after `from`.
pub fn working_days_between(from: DateTime<Utc>, to: DateTime<Utc>) -> f64 {
    let mut seconds: i64 = 0i64;
    let mut segment_start: DateTime<Utc> = from;
    while segment_start < to {
        let next_midnight: DateTime<Utc> = start_of_day(segment_start.date_naive() + Days::new(1));
        let segment_end: DateTime<Utc> = next_midnight.min(to);
        if !is_weekend(segment_start.weekday()) {
            seconds += (segment_end - segment_start).num_seconds();
        }
        segment_start = segment_end;
    }
    seconds as f64 / SECONDS_PER_DAY
}

/// The instant a calendar day starts, in UTC.
pub fn start_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_time(chrono::NaiveTime::MIN).and_utc()
}

fn is_weekend(day: Weekday) -> bool {
    matches!(day, Weekday::Sat | Weekday::Sun)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The instant (UTC) written as in `2026-12-08 06:00`. In December 2026 the 7th is a Monday, the 12th and 13th a weekend.
    fn utc(iso_instant: &str) -> DateTime<Utc> {
        format!("{iso_instant}:00Z").parse().unwrap()
    }

    #[test]
    fn hours_of_one_day_count_as_a_part_of_it() {
        let morning: DateTime<Utc> = utc("2026-12-08 06:00");
        let evening: DateTime<Utc> = utc("2026-12-08 18:00");
        assert_eq!(working_days_between(morning, evening), 0.5);
    }

    #[test]
    fn each_whole_working_day_counts_as_one() {
        let monday: DateTime<Utc> = utc("2026-12-07 00:00");
        let thursday: DateTime<Utc> = utc("2026-12-10 00:00");
        assert_eq!(working_days_between(monday, thursday), 3.0);
    }

    #[test]
    fn the_first_day_counts_for_the_part_left_of_it_and_the_last_for_the_part_that_passed() {
        let monday_noon: DateTime<Utc> = utc("2026-12-07 12:00");
        let wednesday_noon: DateTime<Utc> = utc("2026-12-09 12:00");
        assert_eq!(working_days_between(monday_noon, wednesday_noon), 2.0);
    }

    #[test]
    fn a_part_of_the_last_day_is_added_to_the_whole_days_before_it() {
        let monday: DateTime<Utc> = utc("2026-12-07 00:00");
        let wednesday_noon: DateTime<Utc> = utc("2026-12-09 12:00");
        assert_eq!(working_days_between(monday, wednesday_noon), 2.5);
    }

    #[test]
    fn a_weekend_in_between_does_not_count() {
        // Half of Friday and half of Monday.
        let friday_noon: DateTime<Utc> = utc("2026-12-11 12:00");
        let monday_noon: DateTime<Utc> = utc("2026-12-14 12:00");
        assert_eq!(working_days_between(friday_noon, monday_noon), 1.0);
    }

    #[test]
    fn none_of_several_weekends_in_between_counts() {
        // Three full working weeks.
        let first_monday: DateTime<Utc> = utc("2026-12-07 00:00");
        let fourth_monday: DateTime<Utc> = utc("2026-12-28 00:00");
        assert_eq!(working_days_between(first_monday, fourth_monday), 15.0);
    }

    #[test]
    fn time_that_starts_during_a_weekend_counts_from_monday() {
        let saturday_evening: DateTime<Utc> = utc("2026-12-12 20:00");
        let monday_noon: DateTime<Utc> = utc("2026-12-14 12:00");
        assert_eq!(working_days_between(saturday_evening, monday_noon), 0.5);
    }

    #[test]
    fn time_entirely_inside_a_weekend_counts_for_nothing() {
        let saturday: DateTime<Utc> = utc("2026-12-12 01:00");
        let sunday: DateTime<Utc> = utc("2026-12-13 23:00");
        assert_eq!(working_days_between(saturday, sunday), 0.0);
    }

    #[test]
    fn no_working_day_passes_between_an_instant_and_an_earlier_one() {
        let tuesday: DateTime<Utc> = utc("2026-12-08 00:00");
        let wednesday: DateTime<Utc> = utc("2026-12-09 00:00");
        assert_eq!(working_days_between(wednesday, tuesday), 0.0);
    }

    #[test]
    fn no_working_day_passes_between_an_instant_and_itself() {
        let wednesday: DateTime<Utc> = utc("2026-12-09 00:00");
        assert_eq!(working_days_between(wednesday, wednesday), 0.0);
    }

    #[test]
    fn a_day_starts_at_midnight_utc() {
        let date: NaiveDate = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        assert_eq!(start_of_day(date), utc("2026-12-09 00:00"));
    }
}
