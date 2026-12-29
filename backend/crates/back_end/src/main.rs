//! The binary entry: reads the environment, connects to the database, takes the lock on one copy of the program, applies the migrations, runs the start-up process, asks for the first sync, then serves the API.

mod environment;
mod server_log;
mod start_up_error;

use std::process::ExitCode;
use std::sync::Arc;

use factory_application::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
use factory_application::ports::gitlab::gitlab_reader::GitlabReader;
use factory_application::ports::program_lock::{HeldProgramLock, ProgramLock};
use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::use_cases::processes::start_up::{PortsOfStartUp, start_up};
use factory_gitlab::GitlabClient;
use factory_host::factory_yaml_file::FactoryYamlFile;
use factory_host::system_clock::SystemClock;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_interface::jobs::first_sync::start_first_sync;
use factory_postgres::PgPool;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::program_lock::PostgresProgramLock;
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

/// Runs alone on its database: refused when another copy runs there, and stopped when the lock that says so is lost.
async fn run() -> Result<(), StartUpError> {
    let environment: Environment = Environment::from_env()?;
    let database: PgPool = factory_postgres::connect(&environment.database_url).await?;
    let held_program_lock: Box<dyn HeldProgramLock> =
        PostgresProgramLock::new(database.clone()).take().await?;
    tokio::select! {
        run_outcome = start_and_serve(environment, database) => run_outcome,
        program_lock_error = held_program_lock.lost() => Err(StartUpError::from(program_lock_error)),
    }
}

async fn start_and_serve(environment: Environment, database: PgPool) -> Result<(), StartUpError> {
    factory_postgres::run_migrations(&database).await?;
    let floor_configurations: PostgresRepositories = PostgresRepositories::new(database.clone());
    let copy_of_gitlab_repositories: CopyOfGitlabRepositories =
        PostgresRepositories::of_copy_of_gitlab(database);
    let factory_yaml_file: FactoryYamlFile = FactoryYamlFile {
        path: environment.floor_configuration_path.clone(),
    };
    let ports_of_start_up: PortsOfStartUp<'_> = PortsOfStartUp {
        sync_runs: copy_of_gitlab_repositories.sync_runs.as_ref(),
        first_configuration_file: &factory_yaml_file,
        floor_configurations: &floor_configurations,
        sample_work_items: &SampleScenario,
        synced_work_items: copy_of_gitlab_repositories.synced_work_items.as_ref(),
        clock: &SystemClock,
    };
    let checked_configuration: CheckedConfiguration =
        start_up(ports_of_start_up, environment.fills_with_sample_work_items).await?;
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
