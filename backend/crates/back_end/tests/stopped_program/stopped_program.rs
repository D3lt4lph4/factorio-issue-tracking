//! The program itself, run on a test database until it stops; used by each test of why it stops at its start.

use std::process::{Command, Output};

use crate::test_database::test_database_server_url;

/// So that a program which wrongly goes on stops at once, before it listens, when the database holds no configuration.
const MISSING_FILE: &str = "does-not-exist.yaml";

/// Starts the program on this schema of the test database, and waits until it stops.
pub async fn stopped_program(schema: &str) -> Output {
    let server_url: String = test_database_server_url();
    let separator: char = if server_url.contains('?') { '&' } else { '?' };
    let database_url: String = format!("{server_url}{separator}options[search_path]={schema}");
    let mut program: Command = Command::new(env!("CARGO_BIN_EXE_factory-back-end"));
    program
        .env("DATABASE_URL", database_url)
        .env("FACTORY_CONFIG", MISSING_FILE)
        .env_remove("GITLAB_URL")
        .env_remove("GITLAB_TOKEN")
        .env_remove("FACTORY_SAMPLE_DATA");
    tokio::task::spawn_blocking(move || program.output().unwrap())
        .await
        .unwrap()
}
