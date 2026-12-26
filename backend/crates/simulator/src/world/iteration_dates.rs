use chrono::{Duration, NaiveDate};

const ITERATION_LENGTH_IN_DAYS: i64 = 14;

/// The dates of a two-week iteration; iterations follow each other without a gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IterationDates {
    pub first_day: NaiveDate,
    pub last_day: NaiveDate,
}

impl IterationDates {
    pub fn of(iteration_number: i64) -> Self {
        let first_day: NaiveDate = first_day_of_iteration_0()
            + Duration::days(ITERATION_LENGTH_IN_DAYS * iteration_number);
        Self {
            first_day,
            last_day: first_day + Duration::days(ITERATION_LENGTH_IN_DAYS - 1),
        }
    }
}

/// The number of the iteration a day falls in; negative before iteration 0.
pub fn iteration_number_on(day: NaiveDate) -> i64 {
    (day - first_day_of_iteration_0())
        .num_days()
        .div_euclid(ITERATION_LENGTH_IN_DAYS)
}

/// A Monday.
fn first_day_of_iteration_0() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 1, 5).expect("a valid date")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iteration_0_starts_on_5_january_2026() {
        assert_eq!(IterationDates::of(0).first_day.to_string(), "2026-01-05");
    }

    #[test]
    fn iteration_0_ends_two_weeks_later_on_18_january_2026() {
        assert_eq!(IterationDates::of(0).last_day.to_string(), "2026-01-18");
    }

    #[test]
    fn an_iteration_starts_the_day_after_the_one_before_ends() {
        assert_eq!(
            IterationDates::of(1).first_day,
            IterationDates::of(0).last_day + Duration::days(1)
        );
    }

    #[test]
    fn the_last_day_of_an_iteration_falls_in_it() {
        let iteration_number: i64 = 3;
        let last_day: NaiveDate = IterationDates::of(iteration_number).last_day;
        assert_eq!(iteration_number_on(last_day), iteration_number);
    }

    #[test]
    fn the_day_before_iteration_0_is_in_iteration_minus_1() {
        let day_before: NaiveDate = IterationDates::of(0).first_day - Duration::days(1);
        assert_eq!(iteration_number_on(day_before), -1);
    }
}
