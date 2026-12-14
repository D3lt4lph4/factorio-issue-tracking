//! An open work item on no line, as the floor lists it beside a line (spilled) or in an ore patch.

use chrono::{DateTime, Utc};
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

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
    /// All the labels of the item, to tell why it is on no line.
    pub labels: Vec<String>,
    /// When the item was last touched in GitLab.
    #[ts(type = "string")]
    pub updated_at: DateTime<Utc>,
}

/// The items as the floor lists them: the longest untouched first.
pub fn stray_items(mut items: Vec<&WorkItem>) -> Vec<StrayItem> {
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
        let listed = stray_items(vec![&recent, &old]);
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
