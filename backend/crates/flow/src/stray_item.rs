//! An open work item on no line, as the floor lists it beside a line (spilled) or in an ore patch.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use factory_domain::client::Client;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::client_of::client_of;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StrayItem {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    /// Ids of the features the item belongs to; empty when none.
    #[ts(type = "Array<number>")]
    pub features: Vec<i64>,
    /// The key of the client the item belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client: Option<String>,
    /// All the labels of the item, to tell why it is on no line.
    pub labels: Vec<String>,
    /// When the item was last touched in GitLab.
    #[ts(type = "string")]
    pub updated_at: DateTime<Utc>,
}

/// The items as the floor lists them: the longest untouched first. `features` maps the id of a work item to the ids
/// of the features it belongs to, for example `{12: [7, 9]}`; an item it does not name belongs to none.
/// `clients` are the clients of the configuration, among which the client of each item is looked for.
pub fn stray_items(
    mut items: Vec<&WorkItem>,
    features: &HashMap<i64, Vec<i64>>,
    clients: &[Client],
) -> Vec<StrayItem> {
    items.sort_by_key(|item| (item.updated_at, item.id));
    items
        .into_iter()
        .map(|item| StrayItem {
            work_item_id: item.id,
            iid: item.iid,
            project_path: item.project_path.clone(),
            title: item.title.clone(),
            web_url: item.web_url.clone(),
            assignees: item.assignees.clone(),
            features: features.get(&item.id).cloned().unwrap_or_default(),
            client: client_of(clients, item).map(|client| client.key.clone()),
            labels: item.labels.clone(),
            updated_at: item.updated_at,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{at, work_item};

    #[test]
    fn the_longest_untouched_comes_first() {
        let mut recent = work_item(1, &["cat::dev"]);
        recent.updated_at = at(10, 0);
        let mut old = work_item(2, &["cat::dev"]);
        old.updated_at = at(8, 0);
        let listed = stray_items(vec![&recent, &old], &HashMap::new(), &[]);
        assert_eq!(
            listed
                .iter()
                .map(|item| item.work_item_id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(listed[0].labels, vec!["cat::dev"]);
        assert_eq!(listed[0].updated_at, at(8, 0));
    }
}
