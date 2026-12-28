//! The binary entry: reads the environment, connects and migrates the database, takes the stored configuration or imports the first, seeds sample data and starts a sync when asked for, then serves the API.

mod server_log;
mod start_up_error;

use std::process::ExitCode;
use std::sync::Arc;

use factory_api::{
    AppState, CheckedConfiguration, ConfigurationInForce, Environment, SyncStartError, router,
    seed_sample_work_items, stored_or_imported_configuration, sync_in_background,
};
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_gitlab::GitlabClient;
use factory_postgres::PgPool;
use tokio::net::TcpListener;

use crate::server_log::start_server_log;
use crate::start_up_error::StartUpError;

const LISTEN_ADDRESS: &str = "0.0.0.0:8700";

#[tokio::main]
async fn main() -> ExitCode {
    start_server_log();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(start_up_error) => {
            tracing::error!("factory-api stopped: {start_up_error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), StartUpError> {
    let environment: Environment = Environment::from_env()?;
    let database: PgPool = prepared_database(&environment.database_url).await?;
    let checked_configuration: CheckedConfiguration =
        stored_or_imported_configuration(&database, &environment.floor_configuration_path).await?;
    if environment.fills_with_sample_work_items {
        fill_with_sample_work_items(&database, &checked_configuration).await?;
    }
    let app_state: AppState = AppState {
        configuration_in_force: ConfigurationInForce::new(checked_configuration),
        database,
        gitlab_client: gitlab_client(&environment)?,
    };
    start_first_sync(&app_state).await;
    serve(app_state).await
}

/// The database with its schema up to date and no sync run left `running` by a process that stopped.
async fn prepared_database(database_url: &str) -> Result<PgPool, StartUpError> {
    let database: PgPool = factory_postgres::connect(database_url).await?;
    factory_postgres::run_migrations(&database).await?;
    factory_postgres::sync_run::fail_interrupted(&database).await?;
    Ok(database)
}

/// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
fn gitlab_client(environment: &Environment) -> Result<Option<GitlabClient>, StartUpError> {
    let (Some(url), Some(token)): (&Option<String>, &Option<String>) =
        (&environment.gitlab_url, &environment.gitlab_token)
    else {
        return Ok(None);
    };
    Ok(Some(GitlabClient::new(url, token)?))
}

/// Built from the configuration the program starts with; one saved afterwards leaves the stored work items alone.
async fn fill_with_sample_work_items(
    database: &PgPool,
    checked_configuration: &CheckedConfiguration,
) -> Result<(), StartUpError> {
    let Ok(floor_configuration): &Result<Arc<FloorConfiguration>, Vec<PlacedFault>> =
        &checked_configuration.floor_configuration
    else {
        tracing::warn!("no sample work item is made up: the stored configuration has faults");
        return Ok(());
    };
    let saved_work_item_count: usize =
        seed_sample_work_items(database, floor_configuration, chrono::Utc::now())
            .await
            .map_err(StartUpError::SampleWorkItems)?;
    if saved_work_item_count > 0 {
        tracing::info!("saved {saved_work_item_count} sample work items");
    }
    Ok(())
}

/// In the background: start-up does not wait for GitLab, and goes on when the sync cannot start.
async fn start_first_sync(app_state: &AppState) {
    match sync_in_background(app_state).await {
        Ok(_) => {}
        Err(SyncStartError::GitlabNotConfigured) => {
            tracing::info!("GitLab is not configured (GITLAB_URL, GITLAB_TOKEN); sync is off");
        }
        Err(SyncStartError::FaultyConfiguration(error)) => {
            tracing::warn!("the first sync is not started: {error}");
        }
        Err(SyncStartError::Store(store_error)) => {
            tracing::error!("could not start the first sync: {store_error}");
        }
    }
}

async fn serve(app_state: AppState) -> Result<(), StartUpError> {
    let listener: TcpListener = tokio::net::TcpListener::bind(LISTEN_ADDRESS)
        .await
        .map_err(|source: std::io::Error| StartUpError::Listen {
            address: LISTEN_ADDRESS,
            source,
        })?;
    tracing::info!("factory-api listening on {LISTEN_ADDRESS}");
    axum::serve(listener, router(app_state))
        .await
        .map_err(StartUpError::Serve)
}
