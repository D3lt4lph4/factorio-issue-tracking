use factory_application::ports::machine::first_configuration_file_error::FirstConfigurationFileError;
use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::floor_plan::FloorPlan;
use std::path::Path;

use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_host::factory_yaml_file::load_floor_plan;
use factory_postgres::repositories::floor_configuration;
use factory_postgres::{PgPool, StoreError};

use crate::gitlab_layout::{GitlabLayout, GitlabLayoutError};

/// Why there is no configuration to build the simulated GitLab from.
#[derive(Debug, thiserror::Error)]
pub enum ConfiguredLayoutError {
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("reading the configuration {file_path}: {source}")]
    File {
        file_path: String,
        source: FirstConfigurationFileError,
    },
    #[error("the configuration {file_path} cannot be simulated: {source}")]
    FileNotSimulated {
        file_path: String,
        source: GitlabLayoutError,
    },
}

/// The simulated GitLab laid out as the newest configuration in the database of the back end says, so that both work on
/// the same one. The file is read without a database, or when the database holds no configuration yet, or not even
/// the tables, which the back end makes: the back end then imports that file. It is read too when the stored configuration cannot be simulated: that one is changed through the
/// running back end, which must therefore still find a simulator to start with.
pub async fn configured_gitlab_layout(
    database: Option<&PgPool>,
    floor_configuration_path: &Path,
) -> Result<GitlabLayout, ConfiguredLayoutError> {
    if let Some(database) = database
        && let Some(gitlab_layout) = gitlab_layout_of_stored_configuration(database).await?
    {
        return Ok(gitlab_layout);
    }
    gitlab_layout_of_file(floor_configuration_path)
}

/// `None` when no configuration is stored or can be yet, or when the newest cannot be simulated; the log then says why.
async fn gitlab_layout_of_stored_configuration(
    database: &PgPool,
) -> Result<Option<GitlabLayout>, StoreError> {
    if !floor_configuration::table_exists(database).await? {
        return Ok(None);
    }
    let Some(saved_floor_configuration): Option<SavedFloorConfiguration> =
        floor_configuration::newest(database).await?
    else {
        return Ok(None);
    };
    let saved_id: i64 = saved_floor_configuration.id;
    match gitlab_layout_of_saved_configuration(saved_floor_configuration) {
        Ok(gitlab_layout) => {
            println!("factory-simulator: using the stored configuration {saved_id}");
            Ok(Some(gitlab_layout))
        }
        Err(reasons) => {
            for reason in reasons {
                eprintln!(
                    "factory-simulator: the stored configuration {saved_id} cannot be simulated, the file is used instead: {reason}"
                );
            }
            Ok(None)
        }
    }
}

/// The layout, or every reason why the configuration gives none.
fn gitlab_layout_of_saved_configuration(
    saved_floor_configuration: SavedFloorConfiguration,
) -> Result<GitlabLayout, Vec<String>> {
    let floor_plan: FloorPlan = saved_floor_configuration
        .floor_configuration
        .and_then(|floor_configuration: FloorConfiguration| {
            validate_floor_configuration(&floor_configuration)
        })
        .map_err(|placed_faults: Vec<PlacedFault>| {
            placed_faults
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })?;
    GitlabLayout::new(&floor_plan)
        .map_err(|gitlab_layout_error: GitlabLayoutError| vec![gitlab_layout_error.to_string()])
}

fn gitlab_layout_of_file(
    floor_configuration_path: &Path,
) -> Result<GitlabLayout, ConfiguredLayoutError> {
    let file_path: String = floor_configuration_path.display().to_string();
    let floor_plan: FloorPlan = match load_floor_plan(floor_configuration_path) {
        Ok(floor_plan) => floor_plan,
        Err(source) => return Err(ConfiguredLayoutError::File { file_path, source }),
    };
    let gitlab_layout: GitlabLayout = match GitlabLayout::new(&floor_plan) {
        Ok(gitlab_layout) => gitlab_layout,
        Err(source) => return Err(ConfiguredLayoutError::FileNotSimulated { file_path, source }),
    };
    println!("factory-simulator: using the configuration {file_path}");
    Ok(gitlab_layout)
}
