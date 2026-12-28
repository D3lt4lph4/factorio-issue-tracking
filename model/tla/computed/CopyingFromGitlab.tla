--------------------------- MODULE CopyingFromGitlab ---------------------------
(* The copying from GitLab: what is to read, how it goes, and what is kept     *)
(* once something read is saved.                                               *)
EXTENDS Variables, MembersOfList

\* For each group and project of the configuration, from when its changes are read: shortly before its last reading, or from the beginning. Shortly is ten minutes; none stands for the beginning.
\* @code backend/crates/sync/src/run_sync.rs::issues_to_read
\* @code backend/crates/sync/src/run_sync.rs::OVERLAP_MINUTES
WhatToReadFromGitlab ==
    LET scope == floorConfiguration.gitlab
        gitlabScopeParts == {[kind |-> "group", path |-> path] : path \in Members(scope.groups)}
            \cup {[kind |-> "project", path |-> path] : path \in Members(scope.projects)}
        readings(gitlabScopePart) ==
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart = gitlabScopePart}
        changedSince(gitlabScopePart) ==
            IF readings(gitlabScopePart) = {}
            THEN None
            ELSE (CHOOSE reading \in readings(gitlabScopePart) : TRUE).lastReadAt - 10
    IN  {[gitlabScopePart |-> gitlabScopePart, changedSince |-> changedSince(gitlabScopePart)] :
            gitlabScopePart \in gitlabScopeParts}

\* The latest sync run and the last one that succeeded. Each is none when there is no such run.
\* @code backend/crates/api/src/route/sync_status.rs::sync_status
SyncStatus ==
    LET latestOf(runs) == IF runs = {} THEN None ELSE
            CHOOSE syncRun \in runs : \A otherSyncRun \in runs : otherSyncRun.id <= syncRun.id
    IN  [latestSyncRun |-> latestOf(syncRuns),
         lastSucceededSyncRun |-> latestOf({syncRun \in syncRuns : syncRun.state = "succeeded"})]

\* The sync runs that have not ended.
\* @code backend/crates/domain/src/sync_run.rs::SyncState
RunningSyncRuns == {syncRun \in syncRuns : syncRun.state = "running"}

\* No two of these things have the same id.
\* @checking
HaveDifferentIds(things) == \A thing, otherThing \in things : thing.id = otherThing.id => thing = otherThing

\* Every work item and feature that the copy names is in the copy.
\* @checking
PointsOnlyWithinItself(someFloor) ==
    LET workItemIds == {workItem.id : workItem \in someFloor.workItems}
        featureIds == {feature.id : feature \in someFloor.features}
    IN  /\ \A labelChange \in someFloor.labelChanges : labelChange.workItemId \in workItemIds
        /\ \A mergeRequest \in someFloor.mergeRequests : mergeRequest.workItemId \in workItemIds \cup {None}
        /\ \A featureMembership \in someFloor.featureMemberships :
            featureMembership.workItemId \in workItemIds /\ featureMembership.featureId \in featureIds

\* The merge requests kept once these are saved: one known already is replaced.
\* @code backend/crates/store/src/merge_request.rs::upsert
MergeRequestsOnceSaved(readMergeRequests) ==
    {mergeRequest \in syncedFloor.mergeRequests :
        \A readMergeRequest \in readMergeRequests : readMergeRequest.id # mergeRequest.id}
    \cup readMergeRequests

\* The features kept once these are saved: one read without a state keeps the state it had.
\* @code backend/crates/store/src/feature.rs::upsert
FeaturesOnceSaved(readFeatures) ==
    LET known(readFeature) == {feature \in syncedFloor.features : feature.id = readFeature.id}
        savedFeature(readFeature) ==
            IF readFeature.state = None /\ known(readFeature) # {}
            THEN CHOOSE feature \in known(readFeature) : TRUE
            ELSE readFeature
    IN  {feature \in syncedFloor.features : \A readFeature \in readFeatures : readFeature.id # feature.id}
        \cup {savedFeature(readFeature) : readFeature \in readFeatures}
================================================================================
