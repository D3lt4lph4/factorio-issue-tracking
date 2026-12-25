/// How much the starting world holds.
#[derive(Debug, Clone, PartialEq)]
pub struct StartingSize {
    /// Open issues of each line that feeds another line: on its steps and, when it has a storage, the rest stored;
    /// without a storage, spread over the steps.
    pub open_issue_count_per_feeding_line: u32,
    /// Issues waiting in the storage of each line that has one and feeds no other line.
    pub stored_issue_count: u32,
    /// Closed issues of the past per line (finished or released), plus a few per exit.
    pub closed_issue_count_per_line: u32,
    pub feature_count: u32,
    /// How far back label changes may be dated.
    pub history_days: u32,
}

impl Default for StartingSize {
    fn default() -> Self {
        Self {
            open_issue_count_per_feeding_line: 20,
            stored_issue_count: 300,
            closed_issue_count_per_line: 25,
            feature_count: 6,
            history_days: 60,
        }
    }
}
