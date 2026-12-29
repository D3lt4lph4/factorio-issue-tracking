//! Each synced work item joined once with everything synced about it.

use crate::aggregates::floor_configuration::client::Client;
use std::collections::HashMap;

use crate::aggregates::feature::Feature;
use crate::aggregates::feature::feature_state::FeatureState;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorPlan;
use crate::computed::synced_floor::SyncedFloor;
use crate::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;
use crate::computed::synced_floor::label_change_of_work_item::LabelChangeOfWorkItem;
use crate::computed::synced_floor::merge_request_of_work_item::MergeRequestOfWorkItem;

use crate::computed::place_of_work_item::client_of::client_of;

/// A work item with what was synced about it: its label changes, its merge requests, its features and its client.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkItemWithHistory<'a> {
    pub work_item: &'a WorkItem,
    /// In the order they were synced.
    pub label_changes: Vec<&'a LabelChange>,
    /// Those that count for the work item: the open and the merged ones.
    pub merge_requests: Vec<&'a MergeRequest>,
    /// The features it belongs to, among those that have a card.
    pub feature_ids: Vec<String>,
    /// The key of the client it belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client_key: Option<&'a str>,
}

/// One per synced work item, in the same order.
pub fn work_items_with_history<'a>(
    floor_plan: &'a FloorPlan,
    synced_floor: &'a SyncedFloor,
) -> Vec<WorkItemWithHistory<'a>> {
    let label_changes: HashMap<i64, Vec<&LabelChange>> =
        grouped_per_work_item(synced_floor.label_changes.iter().map(
            |label_change_of_work_item: &LabelChangeOfWorkItem| {
                (
                    label_change_of_work_item.work_item_id,
                    &label_change_of_work_item.label_change,
                )
            },
        ));
    let merge_requests: HashMap<i64, Vec<&MergeRequest>> = grouped_per_work_item(
        synced_floor
            .merge_requests
            .iter()
            // A merge request in state `closed` was abandoned: it is as if the work item had none.
            .filter(|merge_request_of_work_item: &&MergeRequestOfWorkItem| {
                merge_request_of_work_item.merge_request.state != "closed"
            })
            .map(|merge_request_of_work_item: &MergeRequestOfWorkItem| {
                (
                    merge_request_of_work_item.work_item_id,
                    &merge_request_of_work_item.merge_request,
                )
            }),
    );
    let feature_ids: HashMap<i64, Vec<String>> = grouped_per_work_item(
        synced_floor
            .feature_memberships
            .iter()
            .filter(
                |feature_membership_of_work_item: &&FeatureMembershipOfWorkItem| {
                    shown_features(synced_floor).any(|feature: &Feature| {
                        feature.id
                            == feature_membership_of_work_item
                                .feature_membership
                                .feature_id
                    })
                },
            )
            .map(
                |feature_membership_of_work_item: &FeatureMembershipOfWorkItem| {
                    (
                        feature_membership_of_work_item.work_item_id,
                        feature_membership_of_work_item
                            .feature_membership
                            .feature_id
                            .clone(),
                    )
                },
            ),
    );
    synced_floor
        .work_items
        .iter()
        .map(|work_item: &WorkItem| WorkItemWithHistory {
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
            client_key: client_of(&floor_plan.clients, work_item)
                .map(|client: &Client| client.key.as_str()),
        })
        .collect()
}

/// A feature closed at its source has no card, and the work items no longer name it.
pub fn shown_features(synced_floor: &SyncedFloor) -> impl Iterator<Item = &Feature> {
    synced_floor
        .features
        .iter()
        .filter(|feature: &&Feature| feature.state != Some(FeatureState::Closed))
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
