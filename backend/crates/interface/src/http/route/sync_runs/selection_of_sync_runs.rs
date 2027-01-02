use serde::Deserialize;

/// The selections of the sync runs that are served, each written in the address as its name in the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SelectionOfSyncRuns {
    LatestSyncRun,
    LastSucceededSyncRun,
}
