use chrono::{DateTime, Utc};

/// The period a floor snapshot is about: the floor as it stands at `now`, and what left it since `released_since`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotPeriod {
    pub now: DateTime<Utc>,
    /// Count only items released (or closed through an exit) at or after this instant; all of them when `None`.
    pub released_since: Option<DateTime<Utc>>,
}
