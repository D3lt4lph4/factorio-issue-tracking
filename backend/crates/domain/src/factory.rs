use serde::Serialize;
use ts_rs::TS;

use crate::check::Check;
use crate::feature::FeatureSource;
use crate::gitlab_scope::GitlabScope;
use crate::line::Line;

/// The whole validated configuration: what is read from GitLab, how features are found, the lines in file order, and the checks.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Factory {
    pub gitlab: GitlabScope,
    pub feature_source: FeatureSource,
    pub lines: Vec<Line>,
    pub checks: Vec<Check>,
}
