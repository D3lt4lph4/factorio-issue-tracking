//! A stored configuration with a fault, which only someone else than the program can have written: the program does not start on
//! it, says how to repair it, and starts once it is. With a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "stopped_program/stopped_program.rs"]
mod stopped_program;
#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::Path;
use std::process::Output;

use factory_application::configuration_in_force::ConfigurationInForce;
use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_application::use_cases::processes::start_up::start_up_process_error::StartUpProcessError;
use factory_application::use_cases::processes::start_up::stored_or_imported_configuration::stored_or_imported_configuration;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_floor_configuration_document::json_document::document_of;
use factory_host::factory_yaml_file::{FactoryYamlFile, load_floor_configuration};
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::repair_of_stored_configuration::RepairOfStoredConfiguration;
use factory_postgres::{PgPool, floor_configuration};

use crate::stopped_program::stopped_program;
use crate::test_database::TestDatabase;

/// The development line and its review step in `factory.yaml`.
const DEVELOPMENT_LINE_INDEX: usize = 3;
const REVIEW_STEP_INDEX: usize = 1;

fn repository_yaml_file() -> FactoryYamlFile {
    FactoryYamlFile {
        path: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml"),
    }
}

fn repository_configuration() -> FloorConfiguration {
    load_floor_configuration(&repository_yaml_file().path).unwrap()
}

/// The repository's configuration with its development line named `line_name`.
fn configuration_naming_development(line_name: &str) -> FloorConfiguration {
    let mut floor_configuration: FloorConfiguration = repository_configuration();
    floor_configuration.lines[DEVELOPMENT_LINE_INDEX].name = line_name.to_string();
    floor_configuration
}

/// Stores the repository's configuration with a review that has no place, as nobody can through the program; returns how
/// to repair it.
async fn store_faulty_configuration(pool: &PgPool) -> RepairOfStoredConfiguration {
    let mut floor_configuration: FloorConfiguration = repository_configuration();
    floor_configuration.lines[DEVELOPMENT_LINE_INDEX].steps[REVIEW_STEP_INDEX].place_count = 0;
    let saved_floor_configuration: SavedFloorConfiguration =
        floor_configuration::save(pool, &document_of(&floor_configuration))
            .await
            .unwrap();
    RepairOfStoredConfiguration {
        saved_id: saved_floor_configuration.id,
    }
}

/// The configuration a start takes on this database, with the `factory.yaml` of the repository.
async fn configuration_at_start(pool: &PgPool) -> Result<FloorConfiguration, StartUpProcessError> {
    let configuration_in_force: ConfigurationInForce = stored_or_imported_configuration(
        &repository_yaml_file(),
        &PostgresRepositories::new(pool.clone()),
    )
    .await?;
    Ok(configuration_in_force.floor_configuration)
}

#[tokio::test]
async fn the_program_stops_telling_the_place_of_the_fault() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    store_faulty_configuration(&test_database.pool).await;
    let program: Output = stopped_program(&test_database.schema).await;
    assert!(!program.status.success());
    let server_log: String = String::from_utf8(program.stderr).unwrap();
    assert!(
        server_log.contains(
            "- lines.development.steps[1].place_count: step `Review` of line `development` has place_count = 0"
        ),
        "{server_log}"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_program_stops_telling_how_to_repair_the_configuration() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let repair: RepairOfStoredConfiguration = store_faulty_configuration(&test_database.pool).await;
    let program: Output = stopped_program(&test_database.schema).await;
    let server_log: String = String::from_utf8(program.stderr).unwrap();
    for statement in [
        repair.statement_saving_a_corrected_copy("WRONG TEXT", "CORRECTED TEXT"),
        repair.statement_going_back(),
    ] {
        assert!(server_log.contains(&statement), "{server_log}");
    }
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_start_after_saving_a_corrected_copy_takes_the_corrected_one() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let repair: RepairOfStoredConfiguration = store_faulty_configuration(pool).await;
    assert!(configuration_at_start(pool).await.is_err());
    let right_place_count: u32 = repository_configuration().lines[DEVELOPMENT_LINE_INDEX].steps
        [REVIEW_STEP_INDEX]
        .place_count;
    let statement: String = repair.statement_saving_a_corrected_copy(
        r#""place_count":0"#,
        &format!(r#""place_count":{right_place_count}"#),
    );
    sqlx::query(&statement).execute(pool).await.unwrap();
    assert_eq!(
        configuration_at_start(pool).await.unwrap(),
        repository_configuration()
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_start_after_going_back_takes_the_configuration_saved_before() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let earlier_floor_configuration: FloorConfiguration =
        configuration_naming_development("Earlier");
    floor_configuration::save(pool, &document_of(&earlier_floor_configuration))
        .await
        .unwrap();
    let repair: RepairOfStoredConfiguration = store_faulty_configuration(pool).await;
    sqlx::query(&repair.statement_going_back())
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(
        configuration_at_start(pool).await.unwrap(),
        earlier_floor_configuration
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_start_after_going_back_from_the_only_configuration_imports_the_file() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let repair: RepairOfStoredConfiguration = store_faulty_configuration(pool).await;
    sqlx::query(&repair.statement_going_back())
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(
        configuration_at_start(pool).await.unwrap(),
        repository_configuration()
    );
    test_database.drop_schema().await;
}
