use factory_domain::client::Client;
use factory_domain::line::Line;
use indexmap::IndexMap;

use crate::error::ConfigError;
use crate::floor_configuration_file::ClientFile;

/// The clients in file order. Each is told by a label, by projects, or both: one with neither could own no work item.
pub fn validate_clients(
    client_files: &IndexMap<String, ClientFile>,
) -> Result<Vec<Client>, ConfigError> {
    client_files
        .iter()
        .map(|(client_key, client_file)| {
            let label = client_file
                .label
                .as_ref()
                .filter(|label| !label.trim().is_empty());
            if label.is_none() && client_file.projects.is_empty() {
                return Err(ConfigError::ClientWithoutLabelOrProject {
                    client_key: client_key.clone(),
                });
            }
            Ok(Client {
                key: client_key.clone(),
                name: client_file.name.clone(),
                label: label.cloned(),
                projects: client_file.projects.clone(),
            })
        })
        .collect()
}

/// A line that is only for a client must name one the `clients` section lists.
pub fn validate_line_clients(lines: &[Line], clients: &[Client]) -> Result<(), ConfigError> {
    for line in lines {
        if let Some(client_key) = line.only.as_ref().and_then(|only| only.client.as_ref())
            && !clients.iter().any(|client| &client.key == client_key)
        {
            return Err(ConfigError::UnknownClient {
                line_key: line.key.clone(),
                client_key: client_key.clone(),
            });
        }
    }
    Ok(())
}
