//! Each synced work item joined once with everything synced about it.

use std::collections::HashMap;

use factory_domain::factory::Factory;
use factory_domain::feature::{Feature, FeatureState};
use factory_domain::label_change::LabelChange;
use factory_domain::merge_request::MergeRequest;
use factory_domain::synced_factory::SyncedFactory;
use factory_domain::work_item::WorkItem;

use crate::client_of::client_of;

/// A work item with what was synced about it: its label changes, its merge requests, its features and its client.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkItemWithHistory<'a> {
    pub work_item: &'a WorkItem,
    /// In the order they were synced.
    pub label_changes: Vec<&'a LabelChange>,
    /// Those that count for the work item: the open and the merged ones.
    pub merge_requests: Vec<&'a MergeRequest>,
    /// The features it belongs to, among those that have a card.
    pub feature_ids: Vec<i64>,
    /// The key of the client it belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client_key: Option<&'a str>,
}

/// One per synced work item, in the same order.
pub fn work_items_with_history<'a>(
    factory: &'a Factory,
    synced_factory: &'a SyncedFactory,
) -> Vec<WorkItemWithHistory<'a>> {
    let label_changes = grouped_per_work_item(
        synced_factory
            .label_changes
            .iter()
            .map(|label_change| (label_change.work_item_id, label_change)),
    );
    let merge_requests = grouped_per_work_item(
        synced_factory
            .merge_requests
            .iter()
            // A merge request in state `closed` was abandoned: it is as if the work item had none.
            .filter(|merge_request| merge_request.state != "closed")
            .filter_map(|merge_request| Some((merge_request.work_item_id?, merge_request))),
    );
    let feature_ids = grouped_per_work_item(
        synced_factory
            .feature_memberships
            .iter()
            .filter(|feature_membership| {
                shown_features(synced_factory)
                    .any(|feature| feature.id == feature_membership.feature_id)
            })
            .map(|feature_membership| {
                (
                    feature_membership.work_item_id,
                    feature_membership.feature_id,
                )
            }),
    );
    synced_factory
        .work_items
        .iter()
        .map(|work_item| WorkItemWithHistory {
            work_item,
            label_changes: label_changes
                .get(&work_item.id)
                .cloned()
                .unwrap_or_default(),
            merge_requests: merge_requests
                .get(&work_item.id)
                .cloned()
                .unwrap_or_default(),
            feature_ids: feature_ids.get(&work_item.id).cloned().unwrap_or_default(),
            client_key: client_of(&factory.clients, work_item).map(|client| client.key.as_str()),
        })
        .collect()
}

/// A feature closed at its source has no card, and the work items no longer name it.
pub fn shown_features(synced_factory: &SyncedFactory) -> impl Iterator<Item = &Feature> {
    synced_factory
        .features
        .iter()
        .filter(|feature| feature.state != Some(FeatureState::Closed))
}

/// The things of each work item, by its id, in the order given.
fn grouped_per_work_item<T>(things: impl Iterator<Item = (i64, T)>) -> HashMap<i64, Vec<T>> {
    let mut things_per_work_item: HashMap<i64, Vec<T>> = HashMap::new();
    for (work_item_id, thing) in things {
        things_per_work_item
            .entry(work_item_id)
            .or_default()
            .push(thing);
    }
    things_per_work_item
}
