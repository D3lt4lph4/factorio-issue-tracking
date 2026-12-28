----------------------- MODULE InvariantsOfCopyOfGitlab ------------------------
(* What must always be true of the copy of GitLab as it is kept, between two   *)
(* saves of a sync run too, and of the sync runs.                              *)
EXTENDS CopyingFromGitlab, SyncedFloor, FiniteSets

\* Every feature membership kept is one in a feature that is kept.
\* @invariant
\* @test backend/crates/infrastructure/postgres/tests/invariants/feature_memberships_point_to_synced_features.rs::every_feature_membership_kept_is_in_a_feature_that_is_kept
FeatureMembershipsPointToSyncedFeatures ==
    {featureMembership.featureId : featureMembership \in FeatureMemberships}
        \subseteq {feature.id : feature \in features}

\* At most one sync run is running.
\* @invariant
\* @test backend/crates/back_end/tests/postgres_integration.rs::only_one_sync_run_runs_at_a_time
AtMostOneSyncRunRunning == Cardinality(RunningSyncRuns) <= 1
================================================================================
