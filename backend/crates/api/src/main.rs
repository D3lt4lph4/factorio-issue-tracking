//! The binary entry: reads the environment, loads the configuration, connects and migrates the database, seeds sample data and starts a sync when asked for, then serves the API.

use std::process::ExitCode;
use std::sync::Arc;

use factory_api::{AppState, Environment, router, seed_sample_data, sync_in_background};
use factory_gitlab::GitlabClient;
use factory_sync::GitlabIssueSource;

const LISTEN_ADDRESS: &str = "0.0.0.0:8700";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("factory-api cannot start: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let environment = Environment::from_env().map_err(|error| error.to_string())?;
    let factory = factory_config::load_factory(&environment.factory_config)
        .map_err(|error| error.to_string())?;
    let database = factory_store::connect(&environment.database_url)
        .await
        .map_err(|error| error.to_string())?;
    factory_store::run_migrations(&database)
        .await
        .map_err(|error| error.to_string())?;

    factory_store::sync_run::fail_interrupted(&database)
        .await
        .map_err(|error| error.to_string())?;
    let gitlab = match (&environment.gitlab_url, &environment.gitlab_token) {
        (Some(url), Some(token)) => Some(Arc::new(GitlabIssueSource {
            client: GitlabClient::new(url, token).map_err(|error| error.to_string())?,
            scope: factory.gitlab.clone(),
            feature_source: factory.feature_source.clone(),
        })),
        _ => None,
    };
    if environment.sample_data {
        let saved = seed_sample_data(&database, &factory, chrono::Utc::now())
            .await
            .map_err(|error| error.to_string())?;
        if saved > 0 {
            println!("factory-api seeded {saved} sample work items");
        }
    }

    let state = AppState {
        factory: Arc::new(factory),
        database,
        gitlab,
    };
    if state.gitlab.is_some() {
        // In the background: start-up does not wait for GitLab.
        match sync_in_background(&state).await {
            Ok(_) => println!("factory-api started a sync"),
            Err(error) => eprintln!(
                "factory-api could not start the first sync: {}",
                error.message
            ),
        }
    } else {
        println!("factory-api: GitLab is not configured (GITLAB_URL, GITLAB_TOKEN); sync is off");
    }
    let listener = tokio::net::TcpListener::bind(LISTEN_ADDRESS)
        .await
        .map_err(|error| format!("cannot listen on {LISTEN_ADDRESS}: {error}"))?;
    println!("factory-api listening on {LISTEN_ADDRESS}");
    axum::serve(listener, router(state))
        .await
        .map_err(|error| error.to_string())
}
