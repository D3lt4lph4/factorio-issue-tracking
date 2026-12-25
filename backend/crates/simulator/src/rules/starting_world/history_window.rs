use chrono::{DateTime, Duration, Utc};

/// The time the history of the starting world is dated in.
#[derive(Debug, Clone, Copy)]
pub struct HistoryWindow {
    pub starts_at: DateTime<Utc>,
    /// The instant the simulator starts.
    pub ends_at: DateTime<Utc>,
}

impl HistoryWindow {
    /// The latest an open issue may have reached the place where it is: shortly before the start, so that an advance
    /// made at the start comes after all of the history.
    pub fn latest_arrival_at(&self) -> DateTime<Utc> {
        self.ends_at - Duration::hours(1)
    }

    /// The latest an issue of the past may have been closed.
    pub fn latest_closing_at(&self) -> DateTime<Utc> {
        self.ends_at - Duration::days(1)
    }
}
