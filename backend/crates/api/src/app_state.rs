use std::sync::Arc;

use factory_domain::factory::Factory;
use factory_store::PgPool;
use factory_sync::GitlabIssueSource;

/// What every route can reach.
#[derive(Clone)]
pub struct AppState {
    pub factory: Arc<Factory>,
    pub database: PgPool,
    /// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
    pub gitlab_issue_source: Option<Arc<GitlabIssueSource>>,
}
