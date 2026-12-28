//! The binary entry: reads the settings and the configuration, builds the starting world, starts the advance timer and serves the GitLab-shaped API.

use factory_simulator::gitlab_layout::GitlabLayout;
use factory_simulator::http_api::simulator_requests::world_summary::WorldSummary;
use factory_simulator::world::World;
use std::process::ExitCode;
use std::time::Duration;

use chrono::Utc;
use factory_postgres::{PgPool, StoreError};
use factory_simulator::configured_gitlab_layout::{
    ConfiguredLayoutError, configured_gitlab_layout,
};
use factory_simulator::http_api::simulator_router::simulator_router;
use factory_simulator::http_api::simulator_state::SimulatorState;
use factory_simulator::rules::starting_world::{WorldStart, starting_world};
use factory_simulator::simulator_settings::{SimulatorSettings, read_settings};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("factory-simulator stopped: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let command_line: Vec<String> = std::env::args().skip(1).collect();
    let simulator_settings: SimulatorSettings =
        read_settings(&command_line, |variable_name: &str| {
            std::env::var(variable_name).ok()
        })
        .map_err(|error: String| format!("reading the settings: {error}"))?;
    let simulator_state: SimulatorState = starting_state(&simulator_settings).await?;
    if simulator_settings.advance_every_seconds > 0 {
        let advance_interval: Duration =
            Duration::from_secs(simulator_settings.advance_every_seconds);
        start_advance_timer(simulator_state.clone(), advance_interval);
    }
    serve(simulator_state, simulator_settings.port).await
}

/// The database of the back end. The simulator may be the first to open it, so its tables may still have to be made.
async fn prepared_database(database_url: &str) -> Result<PgPool, StoreError> {
    let database: PgPool = factory_postgres::connect(database_url).await?;
    factory_postgres::run_migrations(&database).await?;
    Ok(database)
}

/// Reads the configuration and builds the starting world from it.
async fn starting_state(simulator_settings: &SimulatorSettings) -> Result<SimulatorState, String> {
    let database: Option<PgPool> = match &simulator_settings.database_url {
        Some(database_url) => Some(
            prepared_database(database_url)
                .await
                .map_err(|error: StoreError| error.to_string())?,
        ),
        None => None,
    };
    let gitlab_layout: GitlabLayout = configured_gitlab_layout(
        database.as_ref(),
        &simulator_settings.floor_configuration_path,
    )
    .await
    .map_err(|error: ConfiguredLayoutError| error.to_string())?;
    let world_start: WorldStart = WorldStart {
        starting_size: simulator_settings.starting_size.clone(),
        seed: simulator_settings.seed,
        started_at: Utc::now(),
    };
    let world: World = starting_world(&gitlab_layout, &world_start);
    println!(
        "factory-simulator: {} issues, {} merge requests, {} label changes",
        world.issues.len(),
        world.merge_requests.len(),
        world.label_changes.len(),
    );
    Ok(SimulatorState::new(world, gitlab_layout))
}

fn start_advance_timer(simulator_state: SimulatorState, advance_interval: Duration) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(advance_interval).await;
            let world_summary: WorldSummary = simulator_state.advance_to_current_time();
            println!(
                "factory-simulator: advanced ({} so far)",
                world_summary.advance_count
            );
        }
    });
}

async fn serve(simulator_state: SimulatorState, port: u16) -> Result<(), String> {
    let tcp_listener: TcpListener = TcpListener::bind(("127.0.0.1", port))
        .await
        .map_err(|error: std::io::Error| format!("listening on port {port}: {error}"))?;
    println!("factory-simulator: listening on http://127.0.0.1:{port}");
    axum::serve(tcp_listener, simulator_router(simulator_state))
        .await
        .map_err(|error: std::io::Error| format!("serving on port {port}: {error}"))
}
