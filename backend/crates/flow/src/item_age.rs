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

pub fn age_tone(days_in_step: f64, expected_days: f64) -> AgeTone {
    if days_in_step <= expected_days {
        AgeTone::Within
    } else if days_in_step <= expected_days * 2.0 {
        AgeTone::UpToTwice
    } else {
        AgeTone::Beyond
    }
}

/// Days in step divided by the expected days; infinite when nothing was expected but time has passed.
pub fn age_ratio(days_in_step: f64, expected_days: f64) -> f64 {
    if expected_days > 0.0 {
        days_in_step / expected_days
    } else if days_in_step > 0.0 {
        f64::INFINITY
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_at_their_boundaries() {
        assert_eq!(age_tone(0.0, 2.0), AgeTone::Within);
        assert_eq!(age_tone(2.0, 2.0), AgeTone::Within);
        assert_eq!(age_tone(2.1, 2.0), AgeTone::UpToTwice);
        assert_eq!(age_tone(4.0, 2.0), AgeTone::UpToTwice);
        assert_eq!(age_tone(4.1, 2.0), AgeTone::Beyond);
    }

    #[test]
    fn nothing_expected() {
        assert_eq!(age_tone(0.0, 0.0), AgeTone::Within);
        assert_eq!(age_tone(0.5, 0.0), AgeTone::Beyond);
        assert_eq!(age_ratio(0.0, 0.0), 0.0);
        assert_eq!(age_ratio(0.5, 0.0), f64::INFINITY);
    }

    #[test]
    fn ratio() {
        assert_eq!(age_ratio(3.0, 2.0), 1.5);
    }
}
