//! Which client a work item belongs to: the first client, in file order, whose label it carries; failing that, the first
//! whose projects contain the project of the item.

use factory_domain::client::Client;
use factory_domain::work_item::WorkItem;

use crate::path_below::path_below;

/// `clients` in file order. A project is contained on whole path segments: `acme/clients/haropa` contains
/// `acme/clients/haropa/support` and not `acme/clients/haropa-test`.
pub fn client_of<'a>(clients: &'a [Client], work_item: &WorkItem) -> Option<&'a Client> {
    let labelled = |client: &&Client| {
        client
            .label
            .as_ref()
            .is_some_and(|label| work_item.labels.contains(label))
    };
    let in_project = |client: &&Client| {
        client.projects.iter().any(|client_path| {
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

    fn key_of(labels: &[&str], project_path: &str) -> Option<String> {
        let work_item: WorkItem = work_item(1).labelled(labels).in_project(project_path);
        client_of(&clients(), &work_item).map(|client| client.key.clone())
    }

    #[test]
    fn the_client_label_wins_over_the_project() {
        assert_eq!(
            key_of(&["Rouen"], "acme/clients/haropa/support"),
            Some("rouen".to_string())
        );
    }

    #[test]
    fn without_a_client_label_the_project_decides_on_whole_path_segments() {
        assert_eq!(
            key_of(&["cat::support"], "acme/clients/haropa/support"),
            Some("haropa".to_string())
        );
        assert_eq!(
            key_of(&[], "acme/clients/haropa"),
            Some("haropa".to_string())
        );
        assert_eq!(key_of(&[], "acme/clients/haropa-test/support"), None);
    }

    #[test]
    fn two_client_labels_give_the_first_client_listed() {
        assert_eq!(
            key_of(&["Haropa", "Rouen"], "acme/roadmap"),
            Some("rouen".to_string())
        );
    }

    #[test]
    fn neither_a_label_nor_a_project_of_a_client_gives_none() {
        assert_eq!(key_of(&["cat::support"], "acme/roadmap"), None);
    }

    #[test]
    fn a_client_path_contains_the_project_of_that_very_path() {
        assert_eq!(key_of(&[], "acme/clients/rouen"), Some("rouen".to_string()));
    }
}
