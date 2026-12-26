//! How long an item has been at its step compared with the step's expected time.

use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AgeTone {
    /// At most the expected time.
    Within,
    /// More than expected, at most twice.
    UpToTwice,
    Beyond,
}

/// How many times its expected time an item may take before it counts as beyond.
const TIMES_EXPECTED_BEFORE_BEYOND: f64 = 2.0;

/// The working days an item has been at its step, and those expected for the step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkItemAge {
    pub days_in_step: f64,
    pub expected_days: f64,
}

impl WorkItemAge {
    pub fn age_tone(&self) -> AgeTone {
        if self.days_in_step <= self.expected_days {
            AgeTone::Within
        } else if self.days_in_step <= self.expected_days * TIMES_EXPECTED_BEFORE_BEYOND {
            AgeTone::UpToTwice
        } else {
            AgeTone::Beyond
        }
    }

    /// Days in step divided by the expected days; infinite when nothing was expected but time has passed.
    pub fn times_expected(&self) -> f64 {
        if self.expected_days > 0.0 {
            self.days_in_step / self.expected_days
        } else if self.days_in_step > 0.0 {
            f64::INFINITY
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At a step expecting two days.
    fn after_days(days_in_step: f64) -> WorkItemAge {
        WorkItemAge {
            days_in_step,
            expected_days: 2.0,
        }
    }

    fn after_days_with_nothing_expected(days_in_step: f64) -> WorkItemAge {
        WorkItemAge {
            days_in_step,
            expected_days: 0.0,
        }
    }

    #[test]
    fn a_work_item_is_within_its_expected_time_until_that_time_is_over() {
        assert_eq!(after_days(0.0).age_tone(), AgeTone::Within);
        assert_eq!(after_days(2.0).age_tone(), AgeTone::Within);
    }

    #[test]
    fn a_work_item_is_up_to_twice_its_expected_time_until_the_double_is_over() {
        assert_eq!(after_days(2.1).age_tone(), AgeTone::UpToTwice);
        assert_eq!(after_days(4.0).age_tone(), AgeTone::UpToTwice);
        assert_eq!(after_days(4.1).age_tone(), AgeTone::Beyond);
    }

    #[test]
    fn a_work_item_that_just_entered_is_within_even_where_nothing_was_expected() {
        let just_entered: WorkItemAge = after_days_with_nothing_expected(0.0);
        assert_eq!(just_entered.age_tone(), AgeTone::Within);
        assert_eq!(just_entered.times_expected(), 0.0);
    }

    #[test]
    fn a_work_item_is_beyond_as_soon_as_time_passes_where_nothing_was_expected() {
        let half_a_day_later: WorkItemAge = after_days_with_nothing_expected(0.5);
        assert_eq!(half_a_day_later.age_tone(), AgeTone::Beyond);
        assert_eq!(half_a_day_later.times_expected(), f64::INFINITY);
    }

    #[test]
    fn the_days_in_the_step_are_compared_with_those_expected() {
        assert_eq!(after_days(3.0).times_expected(), 1.5);
    }
}
