//! Which configuration the simulator is built from, with a real Postgres.
//! The tests with a database are skipped (each passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use factory_domain::computed::floor_plan::line_plan::LinePlan;
use sqlx::PgPool;
use std::path::{Path, PathBuf};

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_floor_configuration_document::json_document::document_of;
use factory_host::factory_yaml_file::load_floor_configuration;
use factory_postgres::floor_configuration;
use factory_simulator::configured_gitlab_layout::{
    ConfiguredLayoutError, configured_gitlab_layout,
};
use factory_simulator::gitlab_layout::GitlabLayout;

use crate::test_database::TestDatabase;

const MISSING_FILE: &str = "does-not-exist.yaml";
/// The name of the development line in the repository's file.
const LINE_NAME_IN_FILE: &str = "Development";

fn repository_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml")
}

/// The name of the development line in the stored configuration.
const LINE_NAME_IN_DATABASE: &str = "Stored development";

fn development_line_of(floor_configuration: &mut FloorConfiguration) -> &mut Line {
    floor_configuration
        .lines
        .iter_mut()
        .find(|line: &&mut Line| line.key == "development")
        .unwrap()
}

/// The repository's configuration with another name for its development line, to tell it from the file.
fn configuration_to_store() -> FloorConfiguration {
    let mut floor_configuration: FloorConfiguration =
        load_floor_configuration(&repository_file()).unwrap();
    development_line_of(&mut floor_configuration).name = LINE_NAME_IN_DATABASE.to_string();
    floor_configuration
}

fn development_name(gitlab_layout: &GitlabLayout) -> &str {
    let development_line: Option<&LinePlan> = gitlab_layout
        .lines()
        .find(|line: &&LinePlan| line.key == "development");
    &development_line.unwrap().name
}

/// The layout from the repository's file and a database where only this configuration was saved.
async fn layout_with_stored(
    test_database: &TestDatabase,
    floor_configuration: &FloorConfiguration,
) -> GitlabLayout {
    let pool: &PgPool = &test_database.pool;
    floor_configuration::save(pool, &document_of(floor_configuration))
        .await
        .unwrap();
    configured_gitlab_layout(Some(pool), &repository_file())
        .await
        .unwrap()
}

#[tokio::test]
async fn the_stored_configuration_is_simulated_without_reading_the_file() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    floor_configuration::save(pool, &document_of(&configuration_to_store()))
        .await
        .unwrap();
    let gitlab_layout: GitlabLayout = configured_gitlab_layout(Some(pool), Path::new(MISSING_FILE))
        .await
        .unwrap();
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_DATABASE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_file_is_simulated_while_the_database_holds_no_configuration() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let gitlab_layout: GitlabLayout = configured_gitlab_layout(Some(pool), &repository_file())
        .await
        .unwrap();
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_FILE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_file_is_simulated_while_the_database_has_no_table() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create_without_tables().await
    else {
        return;
    };
    let gitlab_layout: GitlabLayout =
        configured_gitlab_layout(Some(&test_database.pool), &repository_file())
            .await
            .unwrap();
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_FILE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_simulator_stores_no_configuration() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    configured_gitlab_layout(Some(pool), &repository_file())
        .await
        .unwrap();
    assert_eq!(floor_configuration::newest(pool).await.unwrap(), None);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_file_is_simulated_while_the_stored_configuration_has_a_step_without_places() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let mut floor_configuration: FloorConfiguration = configuration_to_store();
    development_line_of(&mut floor_configuration).steps[0].place_count = 0;
    let gitlab_layout: GitlabLayout =
        layout_with_stored(&test_database, &floor_configuration).await;
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_FILE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_file_is_simulated_while_the_stored_configuration_reads_nothing_from_gitlab() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let mut floor_configuration: FloorConfiguration = configuration_to_store();
    floor_configuration.gitlab.groups.clear();
    let gitlab_layout: GitlabLayout =
        layout_with_stored(&test_database, &floor_configuration).await;
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_FILE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_file_is_simulated_without_a_database() {
    let gitlab_layout: GitlabLayout = configured_gitlab_layout(None, &repository_file())
        .await
        .unwrap();
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_FILE);
}

#[tokio::test]
async fn the_error_about_a_missing_file_names_it() {
    let error: ConfiguredLayoutError = configured_gitlab_layout(None, Path::new(MISSING_FILE))
        .await
        .unwrap_err();
    assert!(matches!(error, ConfiguredLayoutError::File { .. }));
    assert!(error.to_string().contains(MISSING_FILE));
}
