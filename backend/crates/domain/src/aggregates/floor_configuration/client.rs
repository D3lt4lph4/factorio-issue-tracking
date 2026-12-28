use serde::Serialize;
use ts_rs::TS;

use crate::label::Label;

/// A client the work is done for, told by a label on its work items or by the projects they sit in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Client {
    /// The key of the client in the configuration file, for example `haropa`.
    pub key: String,
    pub name: String,
    /// The label its work items carry, for example `Haropa`; `None` when only its projects tell.
    pub label: Option<Label>,
    /// Full paths of the groups or projects holding its work items, for example `["acme/clients/haropa"]`.
    pub projects: Vec<String>,
}
