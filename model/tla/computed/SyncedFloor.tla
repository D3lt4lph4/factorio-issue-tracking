------------------------------ MODULE SyncedFloor ------------------------------
(* Everything copied from GitLab, as flat lists: what the synced work items    *)
(* hold, each thing with the id of its work item. The rules of the floor read  *)
(* the copy through these lists.                                               *)
EXTENDS Variables

\* The work items of the synced work items.
\* @code backend/crates/domain/src/computed/synced_floor.rs::synced_floor
WorkItems == {syncedWorkItem.workItem : syncedWorkItem \in syncedWorkItems}

\* The label changes of all the synced work items, each with the id of its work item.
\* @code backend/crates/domain/src/computed/synced_floor/label_change_of_work_item.rs::LabelChangeOfWorkItem
\* @code backend/crates/domain/src/computed/synced_floor.rs::synced_floor
LabelChanges ==
    UNION {
        {[workItemId |-> syncedWorkItem.workItem.id,
          label |-> labelChange.label,
          action |-> labelChange.action,
          changedAt |-> labelChange.changedAt] : labelChange \in syncedWorkItem.labelChanges} :
        syncedWorkItem \in syncedWorkItems}

\* The merge requests of all the synced work items, each with the id of its work item.
\* @code backend/crates/domain/src/computed/synced_floor/merge_request_of_work_item.rs::MergeRequestOfWorkItem
\* @code backend/crates/domain/src/computed/synced_floor.rs::synced_floor
MergeRequests ==
    UNION {
        {[id |-> mergeRequest.id,
          workItemId |-> syncedWorkItem.workItem.id,
          repository |-> mergeRequest.repository,
          state |-> mergeRequest.state,
          reviewers |-> mergeRequest.reviewers] : mergeRequest \in syncedWorkItem.mergeRequests} :
        syncedWorkItem \in syncedWorkItems}

\* The feature memberships of all the synced work items, each with the id of its work item.
\* @code backend/crates/domain/src/computed/synced_floor/feature_membership_of_work_item.rs::FeatureMembershipOfWorkItem
\* @code backend/crates/domain/src/computed/synced_floor.rs::synced_floor
FeatureMemberships ==
    UNION {
        {[workItemId |-> syncedWorkItem.workItem.id,
          featureId |-> featureMembership.featureId] : featureMembership \in syncedWorkItem.featureMemberships} :
        syncedWorkItem \in syncedWorkItems}

\* Everything copied from GitLab, together: the work items, what goes with them, and the features.
\* @code backend/crates/domain/src/computed/synced_floor.rs::SyncedFloor
\* @code backend/crates/domain/src/computed/synced_floor.rs::synced_floor
\* @computed_only
SyncedFloor ==
    [workItems |-> WorkItems,
     labelChanges |-> LabelChanges,
     mergeRequests |-> MergeRequests,
     features |-> features,
     featureMemberships |-> FeatureMemberships]
================================================================================
