use serde::Serialize;
use ts_rs::TS;

/// Which parts of GitLab the sync reads, as full paths.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct GitlabScope {
    /// Groups whose issues are all read, subgroups included.
    pub groups: Vec<String>,
    /// Extra single projects whose issues are read.
    pub projects: Vec<String>,
}
