use chrono::{DateTime, TimeZone, Utc};

use crate::computed::served_floor::snapshot_period::SnapshotPeriod;

/// The start of that day of December 2026 (the 7th is a Monday, the 12th and 13th a weekend).
pub fn december(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 0, 0, 0).unwrap()
}

pub fn december_noon(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 12, 0, 0).unwrap()
}

/// The floor as it stands at `now`, counting everything ever released.
pub fn everything_until(now: DateTime<Utc>) -> SnapshotPeriod {
    SnapshotPeriod {
        now,
        released_since: None,
    }
}
