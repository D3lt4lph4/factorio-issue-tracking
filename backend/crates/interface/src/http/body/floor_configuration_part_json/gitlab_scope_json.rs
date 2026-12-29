use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use serde::Serialize;
use ts_rs::TS;

/// Which parts of GitLab the sync reads, as full paths.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "GitlabScope")]
pub struct GitlabScopeJson {
    /// Groups whose issues are all read, subgroups included.
    pub groups: Vec<String>,
    /// Extra single projects whose issues are read.
    pub projects: Vec<String>,
}

impl From<GitlabScope> for GitlabScopeJson {
    fn from(gitlab_scope: GitlabScope) -> Self {
        let GitlabScope { groups, projects }: GitlabScope = gitlab_scope;
        Self { groups, projects }
    }
}
