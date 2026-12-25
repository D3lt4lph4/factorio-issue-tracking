use std::sync::Arc;

use factory_domain::floor_configuration::FloorConfiguration;
use factory_store::PgPool;
use factory_sync::GitlabIssueSource;

/// What every route can reach.
#[derive(Clone)]
pub struct AppState {
    pub floor_configuration: Arc<FloorConfiguration>,
    pub database: PgPool,
    /// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
    pub gitlab_issue_source: Option<Arc<GitlabIssueSource>>,
}
