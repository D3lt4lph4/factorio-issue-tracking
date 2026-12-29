use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

/// A client the work is done for, told by a label on its work items or by the projects they sit in.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Client")]
pub struct ClientJson {
    /// The key of the client in the configuration file, for example `haropa`.
    pub key: String,
    pub name: String,
    /// The label its work items carry, for example `Haropa`; `None` when only its projects tell.
    pub label: Option<String>,
    /// Full paths of the groups or projects holding its work items, for example `["acme/clients/haropa"]`.
    pub projects: Vec<String>,
}

impl From<Client> for ClientJson {
    fn from(client: Client) -> Self {
        let Client {
            key,
            name,
            label,
            projects,
        }: Client = client;
        Self {
            key,
            name,
            label: label.map(|client_label: Label| client_label.to_string()),
            projects,
        }
    }
}
