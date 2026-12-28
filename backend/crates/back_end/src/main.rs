//! The binary entry: reads the environment, connects and migrates the database, takes the stored configuration or imports the first, seeds sample data and starts a sync when asked for, then serves the API.

mod environment;
mod server_log;
mod start_up_error;

use std::process::ExitCode;
use std::sync::Arc;

use factory_application::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
use factory_application::ports::gitlab::gitlab_reader::GitlabReader;
use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::PortsOfSampleWorkItems;
use factory_application::use_cases::commands::sync_runs::fail_interrupted_sync_runs::fail_interrupted_sync_runs;
use factory_gitlab::GitlabClient;
use factory_host::factory_yaml_file::FactoryYamlFile;
use factory_host::system_clock::SystemClock;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_interface::jobs::start_up::{show_sample_work_items, start_first_sync};
use factory_interface::jobs::stored_or_imported_configuration::stored_or_imported_configuration;
use factory_postgres::PgPool;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_sample::SampleScenario;
use tokio::net::TcpListener;

use crate::environment::Environment;
use crate::server_log::start_server_log;
use crate::start_up_error::StartUpError;

const LISTEN_ADDRESS: &str = "0.0.0.0:8700";

#[tokio::main]
async fn main() -> ExitCode {
    start_server_log();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(start_up_error) => {
            tracing::error!("factory-back-end stopped: {start_up_error}");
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
        let ports_of_sample_work_items: PortsOfSampleWorkItems<'_> = PortsOfSampleWorkItems {
            sample_work_items: &SampleScenario,
            synced_work_items: copy_of_gitlab_repositories.synced_work_items.as_ref(),
            clock: &SystemClock,
        };
        show_sample_work_items(ports_of_sample_work_items, &checked_configuration)
            .await
            .map_err(StartUpError::SampleWorkItems)?;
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

async fn serve(app_state: AppState) -> Result<(), StartUpError> {
    let listener: TcpListener = tokio::net::TcpListener::bind(LISTEN_ADDRESS)
        .await
        .map_err(|source: std::io::Error| StartUpError::Listen {
            address: LISTEN_ADDRESS,
            source,
        })?;
    tracing::info!("factory-back-end listening on {LISTEN_ADDRESS}");
    axum::serve(listener, router(app_state))
        .await
        .map_err(StartUpError::Serve)
}
