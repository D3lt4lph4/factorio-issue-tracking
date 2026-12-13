//! The binary entry: reads the settings and the configuration, builds the starting world, starts the advance timer and serves the GitLab-shaped API.

use std::process::ExitCode;
use std::time::Duration;

use chrono::Utc;
use factory_simulator::http_api::advance_now::advance_world;
use factory_simulator::http_api::simulator_router::simulator_router;
use factory_simulator::http_api::simulator_state::SimulatorState;
use factory_simulator::rules::starting_world::starting_world;
use factory_simulator::simulator_settings::read_settings;
use factory_simulator::world::simulated_setup::SimulatedSetup;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("factory-simulator cannot start: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let settings = read_settings(&args, |name| std::env::var(name).ok())?;
    let factory = factory_config::load_factory(&settings.factory_config)
        .map_err(|error| error.to_string())?;
    let setup = SimulatedSetup::new(factory).map_err(|error| error.to_string())?;
    let world = starting_world(&setup, &settings.size, settings.seed, Utc::now());
    println!(
        "factory-simulator: {} issues, {} merge requests, {} label changes; listening on http://127.0.0.1:{}",
        world.issues.len(),
        world.merge_requests.len(),
        world.label_changes.len(),
        settings.port
    );
    let state = SimulatorState::new(world, setup);

    if settings.advance_every_seconds > 0 {
        let timer_state = state.clone();
        let every = Duration::from_secs(settings.advance_every_seconds);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(every).await;
                let summary = advance_world(&timer_state);
                println!(
                    "factory-simulator: advanced ({} so far)",
                    summary.advance_count
                );
            }
        });
    }

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", settings.port))
        .await
        .map_err(|error| format!("cannot listen on port {}: {error}", settings.port))?;
    axum::serve(listener, simulator_router(state))
        .await
        .map_err(|error| error.to_string())
}
