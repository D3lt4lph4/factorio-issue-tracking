//! Elapsed time in working days (Monday to Friday, UTC): calendar time with weekend time removed, fractional.

use chrono::{DateTime, Datelike, Days, NaiveDate, Utc, Weekday};

const SECONDS_PER_DAY: f64 = 86_400.0;

/// Working days between two instants; zero when `to` is not after `from`.
pub fn working_days_between(from: DateTime<Utc>, to: DateTime<Utc>) -> f64 {
    let mut seconds = 0i64;
    let mut cursor = from;
    while cursor < to {
        let next_midnight = start_of_day(cursor.date_naive() + Days::new(1));
        let segment_end = next_midnight.min(to);
        if !is_weekend(cursor.weekday()) {
            seconds += (segment_end - cursor).num_seconds();
        }
        cursor = segment_end;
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
    use chrono::TimeZone;

    fn at(day: u32, hour: u32) -> DateTime<Utc> {
        // December 2026: the 7th is a Monday, the 12th and 13th a weekend.
        Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
    }

    #[test]
    fn same_day() {
        assert_eq!(working_days_between(at(8, 6), at(8, 18)), 0.5);
    }

    #[test]
    fn whole_working_days() {
        assert_eq!(working_days_between(at(7, 0), at(10, 0)), 3.0);
    }

    #[test]
    fn fractional_across_days() {
        assert_eq!(working_days_between(at(7, 12), at(9, 12)), 2.0);
        assert_eq!(working_days_between(at(7, 0), at(9, 12)), 2.5);
    }

    #[test]
    fn across_one_weekend() {
        // Friday noon to Monday noon: half of Friday and half of Monday.
        assert_eq!(working_days_between(at(11, 12), at(14, 12)), 1.0);
    }

    #[test]
    fn across_several_weekends() {
        // Monday 7 December to Monday 28 December: three full working weeks.
        assert_eq!(working_days_between(at(7, 0), at(28, 0)), 15.0);
    }

    #[test]
    fn entering_during_a_weekend() {
        // Saturday evening to Monday noon: only Monday morning counts.
        assert_eq!(working_days_between(at(12, 20), at(14, 12)), 0.5);
    }

    #[test]
    fn entirely_inside_a_weekend() {
        assert_eq!(working_days_between(at(12, 1), at(13, 23)), 0.0);
    }

    #[test]
    fn reversed_or_equal_instants_give_zero() {
        assert_eq!(working_days_between(at(9, 0), at(8, 0)), 0.0);
        assert_eq!(working_days_between(at(9, 0), at(9, 0)), 0.0);
    }

    #[test]
    fn start_of_day_is_midnight_utc() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        assert_eq!(start_of_day(date), at(9, 0));
    }
}
