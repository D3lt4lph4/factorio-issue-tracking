//! The file `factory.yaml`.

use std::path::{Path, PathBuf};

use factory_application::ports::first_configuration_file::FirstConfigurationFile;
use factory_application::ports::first_configuration_file_error::FirstConfigurationFileError;
use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_floor_configuration_document::document_error::DocumentError;
use factory_floor_configuration_document::yaml_document::{
    parse_floor_configuration, written_in_yaml,
};

/// The file `factory.yaml` the program is given.
pub struct FactoryYamlFile {
    pub path: PathBuf,
}

impl FirstConfigurationFile for FactoryYamlFile {
    fn path(&self) -> &Path {
        &self.path
    }

    fn written_floor_configuration(
        &self,
    ) -> Result<WrittenFloorConfiguration, FirstConfigurationFileError> {
        load_written_floor_configuration(&self.path)
    }
}

/// The configuration the file at `path` writes, not checked.
pub fn load_written_floor_configuration(
    path: &Path,
) -> Result<WrittenFloorConfiguration, FirstConfigurationFileError> {
    written_in_yaml(&text_of_file(path)?).map_err(no_configuration_in_file)
}

/// Reads and validates the configuration file at `path`.
pub fn load_floor_configuration(
    path: &Path,
) -> Result<FloorConfiguration, FirstConfigurationFileError> {
    parse_floor_configuration(&text_of_file(path)?).map_err(no_configuration_in_file)
}

fn text_of_file(path: &Path) -> Result<String, FirstConfigurationFileError> {
    std::fs::read_to_string(path).map_err(|source: std::io::Error| {
        FirstConfigurationFileError::Read {
            path: path.to_path_buf(),
            source,
        }
    })
}

fn no_configuration_in_file(document_error: DocumentError) -> FirstConfigurationFileError {
    match document_error {
        DocumentError::Parse(_) => {
            FirstConfigurationFileError::NotAConfiguration(Box::new(document_error))
        }
        DocumentError::Faulty(faults_of_floor_configuration) => {
            FirstConfigurationFileError::Faulty(faults_of_floor_configuration)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_domain::computed::floor_plan::line_plan::Line;
    use factory_domain::computed::floor_plan::storage_plan::Storage;

    #[test]
    fn a_missing_file_names_its_path() {
        let first_configuration_file_error: FirstConfigurationFileError =
            load_floor_configuration(Path::new("does-not-exist.yaml")).unwrap_err();
        assert!(
            first_configuration_file_error
                .to_string()
                .contains("does-not-exist.yaml")
        );
    }

    fn repository_floor_configuration() -> FloorConfiguration {
        let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../factory.yaml");
        load_floor_configuration(&path).unwrap()
    }

    #[test]
    fn the_repository_factory_yaml_loads_with_its_lines_in_order() {
        let floor_configuration: FloorConfiguration = repository_floor_configuration();
        let line_keys: Vec<&str> = floor_configuration
            .lines
            .iter()
            .map(|line: &Line| line.key.as_str())
            .collect();
        assert_eq!(
            line_keys,
            ["functional", "technical", "bugs", "development"]
        );
    }

    #[test]
    fn the_development_line_of_the_repository_factory_yaml_has_a_storage_for_150_work_items() {
        let floor_configuration: FloorConfiguration = repository_floor_configuration();
        let development_line: &Line = floor_configuration
            .lines
            .iter()
            .find(|line: &&Line| line.key == "development")
            .unwrap();
        let storage: &Storage = development_line.storage.as_ref().unwrap();
        assert_eq!(storage.label.as_str(), "dev::backlog");
        assert_eq!(storage.capacity, Some(150));
    }
}
