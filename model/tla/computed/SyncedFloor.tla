------------------------------ MODULE SyncedFloor ------------------------------
(* Everything copied from GitLab, as flat lists: what the synced work items    *)
(* hold, each thing with the id of its work item. The rules of the floor read  *)
(* the copy through these lists.                                               *)
EXTENDS Variables

\* The work items of the synced work items.
\* @code backend/crates/infrastructure/postgres/src/work_item.rs::all
WorkItems == {syncedWorkItem.workItem : syncedWorkItem \in syncedWorkItems}

\* The label changes of all the synced work items, each with the id of its work item.
\* @code backend/crates/infrastructure/postgres/src/label_change.rs::all
LabelChanges ==
    UNION {
        {[workItemId |-> syncedWorkItem.workItem.id,
          label |-> labelChange.label,
          action |-> labelChange.action,
          changedAt |-> labelChange.changedAt] : labelChange \in syncedWorkItem.labelChanges} :
        syncedWorkItem \in syncedWorkItems}

\* The merge requests of all the synced work items, each with the id of its work item.
\* @code backend/crates/infrastructure/postgres/src/merge_request.rs::all
MergeRequests ==
    UNION {
        {[id |-> mergeRequest.id,
          workItemId |-> syncedWorkItem.workItem.id,
          repository |-> mergeRequest.repository,
          state |-> mergeRequest.state,
          reviewers |-> mergeRequest.reviewers] : mergeRequest \in syncedWorkItem.mergeRequests} :
        syncedWorkItem \in syncedWorkItems}

\* The feature memberships of all the synced work items, each with the id of its work item.
\* @code backend/crates/infrastructure/postgres/src/feature_membership.rs::all
FeatureMemberships ==
    UNION {
        {[workItemId |-> syncedWorkItem.workItem.id,
          featureId |-> featureMembership.featureId] : featureMembership \in syncedWorkItem.featureMemberships} :
        syncedWorkItem \in syncedWorkItems}

\* Everything copied from GitLab, together: the work items, what goes with them, and the features.
\* @code backend/crates/domain/src/computed/synced_floor.rs::SyncedFloor
\* @code backend/crates/infrastructure/postgres/src/synced_floor.rs::load
\* @computed_only
SyncedFloor ==
    [workItems |-> WorkItems,
     labelChanges |-> LabelChanges,
     mergeRequests |-> MergeRequests,
     features |-> features,
     featureMemberships |-> FeatureMemberships]
================================================================================
