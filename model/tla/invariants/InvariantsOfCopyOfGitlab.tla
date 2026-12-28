----------------------- MODULE InvariantsOfCopyOfGitlab ------------------------
(* What must always be true of the copy of GitLab as it is kept, between two   *)
(* saves of a sync run too, and of the sync runs.                              *)
EXTENDS CopyingFromGitlab, FiniteSets

\* Every label change kept is one of a work item that is kept.
\* @invariant
\* @test backend/crates/api/tests/invariants/label_changes_point_to_synced_work_items.rs::every_label_change_kept_is_of_a_work_item_that_is_kept
LabelChangesPointToSyncedWorkItems ==
    {labelChange.workItemId : labelChange \in syncedFloor.labelChanges}
        \subseteq {workItem.id : workItem \in syncedFloor.workItems}

\* Every merge request kept is linked to a work item that is kept, or to none.
\* @invariant
\* @test backend/crates/api/tests/invariants/merge_requests_point_to_synced_work_items.rs::every_merge_request_kept_is_linked_to_a_work_item_that_is_kept_or_to_none
MergeRequestsPointToSyncedWorkItems ==
    {mergeRequest.workItemId : mergeRequest \in syncedFloor.mergeRequests}
        \subseteq {workItem.id : workItem \in syncedFloor.workItems} \cup {None}

\* Every feature membership kept is one of a work item that is kept.
\* @invariant
\* @test backend/crates/api/tests/invariants/feature_memberships_point_to_synced_work_items.rs::every_feature_membership_kept_is_of_a_work_item_that_is_kept
FeatureMembershipsPointToSyncedWorkItems ==
    {featureMembership.workItemId : featureMembership \in syncedFloor.featureMemberships}
        \subseteq {workItem.id : workItem \in syncedFloor.workItems}

\* Every feature membership kept is one in a feature that is kept.
\* @invariant
\* @test backend/crates/api/tests/invariants/feature_memberships_point_to_synced_features.rs::every_feature_membership_kept_is_in_a_feature_that_is_kept
FeatureMembershipsPointToSyncedFeatures ==
    {featureMembership.featureId : featureMembership \in syncedFloor.featureMemberships}
        \subseteq {feature.id : feature \in syncedFloor.features}

\* At most one sync run is running.
\* @invariant
\* @test backend/crates/api/tests/postgres_integration.rs::only_one_sync_run_runs_at_a_time
AtMostOneSyncRunRunning == Cardinality(RunningSyncRuns) <= 1
================================================================================
