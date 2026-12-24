//! An open work item on no line, as the floor lists it beside a line (spilled) or in an ore patch.

use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

use crate::work_item_with_history::WorkItemWithHistory;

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

/// The longest untouched first.
pub fn stray_items(mut work_items_with_history: Vec<&WorkItemWithHistory>) -> Vec<StrayItem> {
    work_items_with_history.sort_by_key(|work_item_with_history| {
        let work_item = work_item_with_history.work_item;
        (work_item.updated_at, work_item.id)
    });
    work_items_with_history
        .into_iter()
        .map(stray_item)
        .collect()
}

fn stray_item(work_item_with_history: &WorkItemWithHistory) -> StrayItem {
    let work_item = work_item_with_history.work_item;
    StrayItem {
        work_item_id: work_item.id,
        iid: work_item.iid,
        project_path: work_item.project_path.clone(),
        title: work_item.title.clone(),
        web_url: work_item.web_url.clone(),
        assignees: work_item.assignees.clone(),
        features: work_item_with_history.feature_ids.clone(),
        client: work_item_with_history.client_key.map(str::to_string),
        labels: work_item.labels.clone(),
        updated_at: work_item.updated_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::floor_snapshot;
    use crate::floor_snapshot_fixtures::parking;
    use crate::snapshot_period::SnapshotPeriod;
    use crate::test_fixtures::{december, without_history, work_item};
    use factory_domain::feature::Feature;
    use factory_domain::feature_membership::FeatureMembership;
    use factory_domain::synced_factory::SyncedFactory;

    #[test]
    fn the_longest_untouched_comes_first() {
        let mut recent = work_item(1, &["cat::dev"]);
        recent.updated_at = december(10);
        let mut old = work_item(2, &["cat::dev"]);
        old.updated_at = december(8);
        let listed = stray_items(vec![&without_history(&recent), &without_history(&old)]);
        assert_eq!(
            listed
                .iter()
                .map(|stray_item| stray_item.work_item_id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(listed[0].labels, vec!["cat::dev"]);
        assert_eq!(listed[0].updated_at, december(8));
    }

    #[test]
    fn a_parked_spilled_or_ore_item_lists_the_features_it_belongs_to() {
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: december(7),
        }];
        let work_items = [
            // Parked, spilled, ore; then one of each in no feature.
            work_item(1, &["cat::dev", "dev::stale"]),
            work_item(2, &["cat::dev"]),
            work_item(3, &["cat::support"]),
            work_item(4, &["cat::dev", "dev::stale"]),
            work_item(5, &["cat::dev"]),
            work_item(6, &["cat::support"]),
        ];
        let memberships: Vec<FeatureMembership> = (1..=3)
            .map(|work_item_id| FeatureMembership {
                work_item_id,
                feature_id: 7,
            })
            .collect();
        let floor = floor_snapshot(
            &parking(),
            &SyncedFactory {
                work_items: work_items.to_vec(),
                features: features.to_vec(),
                feature_memberships: memberships.to_vec(),
                ..SyncedFactory::default()
            },
            &SnapshotPeriod {
                now: december(11),
                released_since: None,
            },
        );
        let features_of = |stray_items: &[StrayItem]| -> Vec<(i64, Vec<i64>)> {
            stray_items
                .iter()
                .map(|stray_item| (stray_item.work_item_id, stray_item.features.clone()))
                .collect()
        };
        assert_eq!(
            features_of(&floor.lines[1].parked[0].items),
            vec![(1, vec![7]), (4, vec![])]
        );
        assert_eq!(
            features_of(&floor.lines[1].spilled),
            vec![(2, vec![7]), (5, vec![])]
        );
        assert_eq!(
            features_of(&floor.ore[0].items),
            vec![(3, vec![7]), (6, vec![])]
        );
    }
}
