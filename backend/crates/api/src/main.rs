//! The binary entry: reads the environment, loads the configuration, connects and migrates the database, then serves the API.

use std::process::ExitCode;
use std::sync::Arc;

use factory_api::{AppState, Environment, router};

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

    let state = AppState {
        factory: Arc::new(factory),
        database,
    };
    let listener = tokio::net::TcpListener::bind(LISTEN_ADDRESS)
        .await
        .map_err(|error| format!("cannot listen on {LISTEN_ADDRESS}: {error}"))?;
    println!("factory-api listening on {LISTEN_ADDRESS}");
    axum::serve(listener, router(state))
        .await
        .map_err(|error| error.to_string())
}
