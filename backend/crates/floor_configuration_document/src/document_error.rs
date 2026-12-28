use factory_domain::computed::checks_of_configuration::faults_of_floor_configuration::FaultsOfFloorConfiguration;

/// Why a YAML text gives no configuration.
#[derive(Debug, thiserror::Error)]
pub enum DocumentError {
    #[error("the configuration is not valid YAML for the floor: {0}")]
    Parse(#[from] serde_yaml_ng::Error),
    #[error("{0}")]
    Faulty(FaultsOfFloorConfiguration),
}
