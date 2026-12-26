//! Which configuration the simulator is built from, with a real Postgres.
//! The tests with a database are skipped (each passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../api/tests/test_database/test_database.rs"]
mod test_database;

use factory_domain::line::Line;
use factory_store::floor_configuration::SavedFloorConfiguration;
use sqlx::PgPool;
use std::path::{Path, PathBuf};

use factory_config::{WrittenFloorConfiguration, document_of, load_written_floor_configuration};
use factory_simulator::configured_gitlab_layout::{
    ConfiguredLayoutError, configured_gitlab_layout,
};
use factory_simulator::gitlab_layout::GitlabLayout;
use factory_store::floor_configuration;

use crate::test_database::TestDatabase;

const MISSING_FILE: &str = "does-not-exist.yaml";
/// The name of the development line in the repository's file.
const LINE_NAME_IN_FILE: &str = "Development";

fn repository_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml")
}

/// The name of the development line in the stored configuration.
const LINE_NAME_IN_DATABASE: &str = "Stored development";

/// The repository's configuration with another name for its development line, to tell it from the file.
fn configuration_to_store() -> WrittenFloorConfiguration {
    let mut written_floor_configuration: WrittenFloorConfiguration =
        load_written_floor_configuration(&repository_file()).unwrap();
    written_floor_configuration.lines["development"].name = LINE_NAME_IN_DATABASE.to_string();
    written_floor_configuration
}

/// A configuration stored while each line shipping by train said which way it flows, which its factory says now.
fn configuration_to_store_with_flows_on_its_lines() -> WrittenFloorConfiguration {
    let mut written_floor_configuration: WrittenFloorConfiguration = configuration_to_store();
    for written_line in written_floor_configuration.lines.values_mut() {
        written_line.ships_by = Some("train".to_string());
        written_line.flows = Some("up".to_string());
        written_line.feeds = None;
        written_line.ends_at = Some("done".to_string());
    }
    written_floor_configuration
}

fn development_name(gitlab_layout: &GitlabLayout) -> &str {
    let development_line: Option<&Line> = gitlab_layout
        .lines()
        .find(|line: &&Line| line.key == "development");
    &development_line.unwrap().name
}

/// The layout from the repository's file and a database where only this configuration was saved.
async fn layout_with_stored(
    test_database: &TestDatabase,
    written_floor_configuration: &WrittenFloorConfiguration,
) -> GitlabLayout {
    let pool: &PgPool = &test_database.pool;
    floor_configuration::save(pool, &document_of(written_floor_configuration))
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
async fn a_stored_configuration_with_flows_on_its_lines_is_simulated() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let gitlab_layout: GitlabLayout = layout_with_stored(
        &test_database,
        &configuration_to_store_with_flows_on_its_lines(),
    )
    .await;
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_DATABASE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_stored_configuration_with_categories_is_simulated() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let earlier_document: String =
        document_of(&configuration_to_store()).replace("\"main_label\"", "\"category\"");
    floor_configuration::save(pool, &earlier_document)
        .await
        .unwrap();
    let gitlab_layout: GitlabLayout = configured_gitlab_layout(Some(pool), &repository_file())
        .await
        .unwrap();
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_DATABASE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_stored_configuration_with_earlier_keys_is_simulated() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let earlier_document: String = document_of(&configuration_to_store())
        .replace("\"place_count\"", "\"places\"")
        .replace("\"parked_tanks\"", "\"parked\"");
    floor_configuration::save(pool, &earlier_document)
        .await
        .unwrap();
    let gitlab_layout: GitlabLayout = configured_gitlab_layout(Some(pool), &repository_file())
        .await
        .unwrap();
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_DATABASE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn simulating_a_stored_configuration_with_flows_on_its_lines_leaves_it_stored_as_it_was() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let written_floor_configuration: WrittenFloorConfiguration =
        configuration_to_store_with_flows_on_its_lines();
    layout_with_stored(&test_database, &written_floor_configuration).await;
    let newest_configuration: SavedFloorConfiguration =
        floor_configuration::newest(&test_database.pool)
            .await
            .unwrap()
            .unwrap();
    assert_eq!(
        newest_configuration.document,
        document_of(&written_floor_configuration)
    );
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
    let mut written_floor_configuration: WrittenFloorConfiguration = configuration_to_store();
    written_floor_configuration.lines["development"].steps[0].place_count = 0;
    let gitlab_layout: GitlabLayout =
        layout_with_stored(&test_database, &written_floor_configuration).await;
    assert_eq!(development_name(&gitlab_layout), LINE_NAME_IN_FILE);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_file_is_simulated_while_the_stored_configuration_reads_nothing_from_gitlab() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let mut written_floor_configuration: WrittenFloorConfiguration = configuration_to_store();
    written_floor_configuration.gitlab.groups.clear();
    let gitlab_layout: GitlabLayout =
        layout_with_stored(&test_database, &written_floor_configuration).await;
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
