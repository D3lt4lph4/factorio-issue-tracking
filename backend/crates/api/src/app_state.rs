use std::sync::Arc;

use factory_domain::factory::Factory;
use factory_store::PgPool;

/// What every route can reach.
#[derive(Clone)]
pub struct AppState {
    pub factory: Arc<Factory>,
    pub database: PgPool,
}
