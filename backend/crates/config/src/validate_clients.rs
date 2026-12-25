use factory_domain::client::Client;
use factory_domain::line::Line;
use indexmap::IndexMap;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::{Validated, all_sound, sound_unless};
use crate::written_floor_configuration::WrittenClient;

/// The clients in the order written.
pub fn validate_clients(
    written_clients: &IndexMap<String, WrittenClient>,
) -> Validated<Vec<Client>> {
    all_sound(
        written_clients
            .iter()
            .map(|(client_key, written_client)| validate_client(client_key, written_client)),
    )
}

/// A client is told by a label, by projects, or both: one with neither could own no work item.
fn validate_client(client_key: &str, written_client: &WrittenClient) -> Validated<Client> {
    let label = written_client
        .label
        .as_ref()
        .filter(|label| !label.trim().is_empty());
    if label.is_none() && written_client.projects.is_empty() {
        return Err(vec![
            ConfigurationFault::ClientWithoutLabelOrProject {
                client_key: client_key.to_string(),
            }
            .at(ConfigurationPlace::section("clients").key(client_key)),
        ]);
    }
    Ok(Client {
        key: client_key.to_string(),
        name: written_client.name.clone(),
        label: label.cloned(),
        projects: written_client.projects.clone(),
    })
}

/// A line that is only for a client must name one the `clients` section lists.
pub fn validate_line_clients(lines: &[Line], clients: &[Client]) -> Validated<()> {
    let mut placed_faults = vec![];
    for line in lines {
        if let Some(client_key) = line.only.as_ref().and_then(|only| only.client.as_ref())
            && !clients.iter().any(|client| &client.key == client_key)
        {
            let line_place = ConfigurationPlace::line(&line.key);
            placed_faults.push(
                ConfigurationFault::UnknownClient {
                    line_key: line.key.clone(),
                    client_key: client_key.clone(),
                }
                .at(line_place.key("only").key("client")),
            );
        }
    }
    sound_unless(placed_faults)
}
