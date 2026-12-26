use std::path::PathBuf;

use crate::placed_fault::PlacedFault;

/// Why no configuration could be read from `factory.yaml`.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read the configuration file {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("the configuration is not valid YAML for the floor: {0}")]
    Parse(#[from] serde_yaml_ng::Error),
    #[error(
        "the configuration is not valid YAML for the floor: {0} (its keys of an earlier version were renamed first: the line and column may not be those of the file)"
    )]
    ParseWithRenamedKeys(#[source] serde_yaml_ng::Error),
    /// Every fault the checks found, at least one.
    #[error("{}", every_message(.0))]
    Faulty(Vec<PlacedFault>),
}

/// The message of the only fault, or the messages of all of them, one per line.
fn every_message(placed_faults: &[PlacedFault]) -> String {
    if let [placed_fault] = placed_faults {
        return placed_fault.configuration_fault.to_string();
    }
    let message_lines: String = placed_faults
        .iter()
        .map(|placed_fault: &PlacedFault| format!("\n- {}", placed_fault.configuration_fault))
        .collect();
    format!(
        "the configuration has {} faults:{message_lines}",
        placed_faults.len()
    )
}
