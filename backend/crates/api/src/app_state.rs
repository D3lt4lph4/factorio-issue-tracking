use factory_gitlab::GitlabClient;
use factory_postgres::PgPool;

use crate::configuration_in_force::ConfigurationInForce;

/// What every route can reach.
#[derive(Clone)]
pub struct AppState {
    pub configuration_in_force: ConfigurationInForce,
    pub database: PgPool,
    /// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
    pub gitlab_client: Option<GitlabClient>,
}
