use serde::Serialize;
use ts_rs::TS;

use crate::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;

/// Which parts of GitLab the sync reads, as full paths.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct GitlabScope {
    /// Groups whose issues are all read, subgroups included.
    pub groups: Vec<String>,
    /// Extra single projects whose issues are read.
    pub projects: Vec<String>,
}

impl GitlabScope {
    /// The groups, then the projects, in the order written.
    pub fn parts(&self) -> Vec<GitlabScopePart> {
        let groups = self
            .groups
            .iter()
            .map(|path: &String| GitlabScopePart::Group { path: path.clone() });
        let projects = self
            .projects
            .iter()
            .map(|path: &String| GitlabScopePart::Project { path: path.clone() });
        groups.chain(projects).collect()
    }
}
