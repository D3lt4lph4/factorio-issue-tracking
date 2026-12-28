//! The binary entry: reads the environment, connects and migrates the database, takes the stored configuration or imports the first, seeds sample data and starts a sync when asked for, then serves the API.

mod server_log;
mod start_up_error;

use std::process::ExitCode;
use std::sync::Arc;

use factory_api::{
    AppState, Environment, router, stored_or_imported_configuration, sync_in_background,
};
use factory_application::commands::fail_interrupted_sync_runs::fail_interrupted_sync_runs;
use factory_application::commands::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};
use factory_application::commands::start_sync_run::StartSyncRunError;
use factory_application::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
use factory_application::ports::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::gitlab_reader::GitlabReader;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_gitlab::GitlabClient;
use factory_host::factory_yaml_file::FactoryYamlFile;
use factory_host::system_clock::SystemClock;
use factory_postgres::PgPool;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_sample::SampleScenario;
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
    let floor_configurations: PostgresRepositories = PostgresRepositories::new(database.clone());
    let copy_of_gitlab_repositories: CopyOfGitlabRepositories =
        PostgresRepositories::of_copy_of_gitlab(database);
    // No sync run is left `running` by a process that stopped.
    fail_interrupted_sync_runs(copy_of_gitlab_repositories.sync_runs.as_ref())
        .await
        .map_err(StartUpError::InterruptedSyncRuns)?;
    let factory_yaml_file: FactoryYamlFile = FactoryYamlFile {
        path: environment.floor_configuration_path.clone(),
    };
    let checked_configuration: CheckedConfiguration =
        stored_or_imported_configuration(&factory_yaml_file, &floor_configurations).await?;
    if environment.fills_with_sample_work_items {
        show_sample_work_items(&copy_of_gitlab_repositories, &checked_configuration).await?;
    }
    let app_state: AppState = AppState {
        configuration_in_force: ConfigurationInForce::new(checked_configuration),
        floor_configurations: Arc::new(floor_configurations),
        copy_of_gitlab_repositories,
        gitlab_reader: gitlab_reader(&environment)?,
        clock: Arc::new(SystemClock),
    };
    start_first_sync(&app_state).await;
    serve(app_state).await
}

/// The database with its schema up to date.
async fn prepared_database(database_url: &str) -> Result<PgPool, StartUpError> {
    let database: PgPool = factory_postgres::connect(database_url).await?;
    factory_postgres::run_migrations(&database).await?;
    Ok(database)
}

/// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
fn gitlab_reader(environment: &Environment) -> Result<Option<Arc<dyn GitlabReader>>, StartUpError> {
    let (Some(url), Some(token)): (&Option<String>, &Option<String>) =
        (&environment.gitlab_url, &environment.gitlab_token)
    else {
        return Ok(None);
    };
    Ok(Some(Arc::new(GitlabClient::new(url, token)?)))
}

/// Built from the configuration the program starts with; one saved afterwards leaves the stored work items alone.
async fn show_sample_work_items(
    copy_of_gitlab_repositories: &CopyOfGitlabRepositories,
    checked_configuration: &CheckedConfiguration,
) -> Result<(), StartUpError> {
    let Ok(floor_configuration): &Result<Arc<FloorConfiguration>, Vec<PlacedFault>> =
        &checked_configuration.floor_configuration
    else {
        tracing::warn!("no sample work item is made up: the stored configuration has faults");
        return Ok(());
    };
    let ports_of_sample_work_items: PortsOfSampleWorkItems<'_> = PortsOfSampleWorkItems {
        sample_work_items: &SampleScenario,
        synced_work_items: copy_of_gitlab_repositories.synced_work_items.as_ref(),
        clock: &SystemClock,
    };
    let saved_work_item_count: usize =
        fill_with_sample_work_items(ports_of_sample_work_items, floor_configuration)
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
        Err(StartSyncRunError::GitlabNotConfigured) => {
            tracing::info!("GitLab is not configured (GITLAB_URL, GITLAB_TOKEN); sync is off");
        }
        Err(StartSyncRunError::FaultyConfiguration(error)) => {
            tracing::warn!("the first sync is not started: {error}");
        }
        Err(StartSyncRunError::Repository(repository_error)) => {
            tracing::error!("could not start the first sync: {repository_error}");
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
