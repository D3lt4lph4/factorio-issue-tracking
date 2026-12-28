use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::computed::floor_plan::line_plan::LinePlan;
use crate::label::Label;
use indexmap::IndexMap;

use crate::aggregates::floor_configuration::written_floor_configuration::WrittenClient;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::gitlab_path::is_full_gitlab_path;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, all_sound, sound_unless};

/// The clients in the order written.
pub fn validate_clients(
    written_clients: &IndexMap<String, WrittenClient>,
) -> Validated<Vec<Client>> {
    all_sound(written_clients.iter().map(
        |(client_key, written_client): (&String, &WrittenClient)| {
            validate_client(client_key, written_client)
        },
    ))
}

/// A client is told by a label, by projects, or both.
fn validate_client(client_key: &str, written_client: &WrittenClient) -> Validated<Client> {
    let label: Option<Label> = written_client
        .label
        .as_deref()
        .map(Label::from)
        .filter(|label: &Label| !label.is_blank());
    sound_unless(
        [
            client_without_label_or_project(client_key, label.as_ref(), written_client),
            invalid_client_projects(client_key, &written_client.projects),
        ]
        .concat(),
    )?;
    Ok(Client {
        key: client_key.to_string(),
        name: written_client.name.clone(),
        label,
        projects: written_client.projects.clone(),
    })
}

/// A client with neither could own no work item.
fn client_without_label_or_project(
    client_key: &str,
    label: Option<&Label>,
    written_client: &WrittenClient,
) -> Vec<PlacedFault> {
    if label.is_some() || !written_client.projects.is_empty() {
        return vec![];
    }
    vec![
        ConfigurationFault::ClientWithoutLabelOrProject {
            client_key: client_key.to_string(),
        }
        .at(ConfigurationPlace::section("clients").key(client_key)),
    ]
}

fn invalid_client_projects(client_key: &str, project_paths: &[String]) -> Vec<PlacedFault> {
    project_paths
        .iter()
        .enumerate()
        .filter(|(_, project_path): &(usize, &String)| !is_full_gitlab_path(project_path))
        .map(|(project_index, project_path): (usize, &String)| {
            let projects_place: ConfigurationPlace = ConfigurationPlace::section("clients")
                .key(client_key)
                .key("projects");
            ConfigurationFault::InvalidClientProject {
                client_key: client_key.to_string(),
                path: project_path.clone(),
            }
            .at(projects_place.list_position(project_index))
        })
        .collect()
}

/// A line that is only for a client must name one the `clients` section lists.
pub fn validate_line_clients(lines: &[LinePlan], clients: &[Client]) -> Validated<()> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for line in lines {
        if let Some(client_key) = line
            .only
            .as_ref()
            .and_then(|only: &LineOnly| only.client.as_ref())
            && !clients
                .iter()
                .any(|client: &Client| &client.key == client_key)
        {
            let line_place: ConfigurationPlace = ConfigurationPlace::line(&line.key);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// The client `acme`, told by its label and by these projects.
    fn acme_with_projects(project_paths: &[&str]) -> WrittenClient {
        WrittenClient {
            name: "Acme".to_string(),
            label: Some("Acme".to_string()),
            projects: project_paths
                .iter()
                .map(|project_path: &&str| project_path.to_string())
                .collect(),
        }
    }

    #[test]
    fn a_client_keeps_the_full_paths_of_its_projects() {
        let client: Client =
            validate_client("acme", &acme_with_projects(&["group/acme", "acme"])).unwrap();
        assert_eq!(client.projects, ["group/acme", "acme"]);
    }

    #[test]
    fn a_client_project_that_is_not_a_full_path_is_refused_at_its_place_in_the_list() {
        for invalid_path in ["", "/acme", "acme/", "group//acme", "my group/acme"] {
            let written_client: WrittenClient = acme_with_projects(&["group/acme", invalid_path]);
            let placed_fault: PlacedFault =
                validate_client("acme", &written_client).only_placed_fault();
            assert_eq!(
                placed_fault.configuration_place.to_string(),
                "clients.acme.projects[1]"
            );
            let message: String = placed_fault.configuration_fault.to_string();
            assert!(
                message.contains(&format!("`{invalid_path}` is not a full path")),
                "{message}"
            );
        }
    }
}
