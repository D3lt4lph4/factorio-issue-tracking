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
pub struct ItemAge {
    pub days_in_step: f64,
    pub expected_days: f64,
}

impl ItemAge {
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

    fn after(days_in_step: f64) -> ItemAge {
        ItemAge {
            days_in_step,
            expected_days: 2.0,
        }
    }

    fn after_with_nothing_expected(days_in_step: f64) -> ItemAge {
        ItemAge {
            days_in_step,
            expected_days: 0.0,
        }
    }

    #[test]
    fn tones_at_their_boundaries() {
        assert_eq!(after(0.0).age_tone(), AgeTone::Within);
        assert_eq!(after(2.0).age_tone(), AgeTone::Within);
        assert_eq!(after(2.1).age_tone(), AgeTone::UpToTwice);
        assert_eq!(after(4.0).age_tone(), AgeTone::UpToTwice);
        assert_eq!(after(4.1).age_tone(), AgeTone::Beyond);
    }

    #[test]
    fn nothing_expected() {
        assert_eq!(after_with_nothing_expected(0.0).age_tone(), AgeTone::Within);
        assert_eq!(after_with_nothing_expected(0.5).age_tone(), AgeTone::Beyond);
        assert_eq!(after_with_nothing_expected(0.0).times_expected(), 0.0);
        assert_eq!(
            after_with_nothing_expected(0.5).times_expected(),
            f64::INFINITY
        );
    }

    #[test]
    fn ratio() {
        assert_eq!(after(3.0).times_expected(), 1.5);
    }
}
