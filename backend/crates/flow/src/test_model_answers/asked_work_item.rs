use std::fmt;

use factory_domain::aggregates::synced_work_item::work_item::WorkItem;

use crate::test_fixtures::{WorkItemBuilder, any_work_item};

/// How the model writes an absent value.
const NONE: &str = "none";

const PROJECT_PATH_OF_NO_CLIENT: &str = "acme/product";

/// A work item of the model: only what decides its line, and whether it is closed.
pub struct AskedWorkItem {
    labels: Vec<String>,
    pub client_key: Option<String>,
    created_by_email: bool,
    /// As GitLab writes it: `opened` or `closed`.
    state: String,
}

impl AskedWorkItem {
    /// `columns` are those after the number of the work item.
    pub fn parse(columns: &[&str]) -> AskedWorkItem {
        let [labels, client_key, created_by_email, state]: &[&str] = columns else {
            panic!("a work item needs its labels, a client, an origin and a state: {columns:?}");
        };
        AskedWorkItem {
            labels: labels.split_whitespace().map(str::to_string).collect(),
            client_key: parse_client_key(client_key),
            created_by_email: parse_created_by_email(created_by_email)
                .expect("a work item is created by e-mail or is not"),
            state: state.to_string(),
        }
    }

    /// The model gives the client of a work item, where the code computes it (`client_of`): the work item is put in a
    /// project of that client, or in one of no client.
    pub fn work_item(&self) -> WorkItem {
        let label_names: Vec<&str> = self.labels.iter().map(String::as_str).collect();
        let project_path: String = match &self.client_key {
            Some(client_key) => format!("{}/product", projects_path_of_client(client_key)),
            None => PROJECT_PATH_OF_NO_CLIENT.to_string(),
        };
        WorkItem {
            state: self.state.clone(),
            created_by_email: self.created_by_email,
            ..any_work_item()
                .labelled(&label_names)
                .in_project(&project_path)
        }
    }
}

/// The path of the group that holds the projects of a client.
pub fn projects_path_of_client(client_key: &str) -> String {
    format!("acme/clients/{client_key}")
}

pub fn parse_client_key(client_key: &str) -> Option<String> {
    (client_key != NONE).then(|| client_key.to_string())
}

pub fn parse_created_by_email(created_by_email: &str) -> Option<bool> {
    (created_by_email != NONE).then(|| {
        created_by_email
            .parse()
            .expect("the origin is true, false or none")
    })
}

impl fmt::Display for AskedWorkItem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let origin_words: &str = if self.created_by_email {
            "created by e-mail"
        } else {
            "not created by e-mail"
        };
        write!(
            formatter,
            "  work item: labels [{}], client {}, {origin_words}, {}",
            self.labels.join(", "),
            self.client_key.as_deref().unwrap_or(NONE),
            self.state
        )
    }
}
