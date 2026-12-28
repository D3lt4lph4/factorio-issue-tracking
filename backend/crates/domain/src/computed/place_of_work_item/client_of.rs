//! Which client a work item belongs to: the first client, in file order, whose label it carries; failing that, the first
//! whose projects contain the project of the item.

use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::label::Label;

use crate::computed::place_of_work_item::path_below::path_below;

/// `clients` in file order. A project is contained on whole path segments: `acme/clients/haropa` contains
/// `acme/clients/haropa/support` and not `acme/clients/haropa-test`.
pub fn client_of<'a>(clients: &'a [Client], work_item: &WorkItem) -> Option<&'a Client> {
    let labelled = |client: &&Client| {
        client
            .label
            .as_ref()
            .is_some_and(|label: &Label| work_item.labels.contains(label))
    };
    let in_project = |client: &&Client| {
        client.projects.iter().any(|client_path: &String| {
            // A client may be given one project: its path then is the path of the project itself.
            work_item.project_path == *client_path
                || path_below(client_path, &work_item.project_path).is_some()
        })
    };
    clients
        .iter()
        .find(labelled)
        .or_else(|| clients.iter().find(in_project))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    const PROJECT_OF_NO_CLIENT: &str = "acme/roadmap";
    const LABEL_OF_NO_CLIENT: &str = "cat::support";

    /// Rouen, then Haropa: each told by its name as a label, or by the projects under its path.
    fn clients() -> Vec<Client> {
        vec![
            client("rouen")
                .told_by_label("Rouen")
                .told_by_project("acme/clients/rouen"),
            client("haropa")
                .told_by_label("Haropa")
                .told_by_project("acme/clients/haropa"),
        ]
    }

    /// The key of the client of a work item with these labels, in that project.
    fn key_of(labels: &[&str], project_path: &str) -> Option<String> {
        let work_item: WorkItem = any_work_item().labelled(labels).in_project(project_path);
        client_of(&clients(), &work_item).map(|client: &Client| client.key.clone())
    }

    #[test]
    fn the_client_label_wins_over_the_project() {
        assert_eq!(
            key_of(&["Rouen"], "acme/clients/haropa/support"),
            Some("rouen".to_string())
        );
    }

    #[test]
    fn without_a_client_label_a_project_below_the_path_of_a_client_tells_the_client() {
        assert_eq!(
            key_of(&[LABEL_OF_NO_CLIENT], "acme/clients/haropa/support"),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_project_path_that_only_starts_with_the_letters_of_a_client_path_tells_no_client() {
        assert_eq!(key_of(&[], "acme/clients/haropa-test/support"), None);
    }

    #[test]
    fn two_client_labels_give_the_first_client_listed() {
        assert_eq!(
            key_of(&["Haropa", "Rouen"], PROJECT_OF_NO_CLIENT),
            Some("rouen".to_string())
        );
    }

    #[test]
    fn neither_a_label_nor_a_project_of_a_client_gives_none() {
        assert_eq!(key_of(&[LABEL_OF_NO_CLIENT], PROJECT_OF_NO_CLIENT), None);
    }

    #[test]
    fn a_client_path_contains_the_project_of_that_very_path() {
        assert_eq!(
            key_of(&[], "acme/clients/haropa"),
            Some("haropa".to_string())
        );
    }
}
