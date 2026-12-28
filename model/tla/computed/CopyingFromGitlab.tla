--------------------------- MODULE CopyingFromGitlab ---------------------------
(* The copying from GitLab: what is to read, how it goes, and what is kept     *)
(* once something read is saved.                                               *)
EXTENDS Variables, MembersOfList

\* For each group and project of the configuration, from when its changes are read: shortly before its last reading, or from the beginning. Shortly is ten minutes; none stands for the beginning.
\* @code backend/crates/domain/src/computed/copying_from_gitlab/what_to_read_from_gitlab.rs::what_to_read_from_gitlab
\* @code backend/crates/domain/src/computed/copying_from_gitlab/what_to_read_from_gitlab.rs::OVERLAP_MINUTES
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
\* @code backend/crates/application/src/use_cases/queries/sync_status.rs::sync_status
SyncStatus ==
    LET latestOf(runs) == IF runs = {} THEN None ELSE
            CHOOSE syncRun \in runs : \A otherSyncRun \in runs : otherSyncRun.id <= syncRun.id
    IN  [latestSyncRun |-> latestOf(syncRuns),
         lastSucceededSyncRun |-> latestOf({syncRun \in syncRuns : syncRun.state = "succeeded"})]

\* The sync runs that have not ended.
\* @code backend/crates/domain/src/aggregates/sync_run/sync_state.rs::SyncState
RunningSyncRuns == {syncRun \in syncRuns : syncRun.state = "running"}

\* A work item together with everything a sync run reads about it. It names its features with what GitLab says of them, where a synced work item keeps only its memberships.
\* @code backend/crates/domain/src/computed/copying_from_gitlab/reading_of_work_item.rs::SyncedWorkItem
ReadingOfWorkItem ==
    [workItem : WorkItem,
     labelChanges : SUBSET LabelChange,
     mergeRequests : SUBSET MergeRequest,
     features : SUBSET Feature]

\* No two of these things have the same id.
\* @checking
HaveDifferentIds(things) == \A thing, otherThing \in things : thing.id = otherThing.id => thing = otherThing

\* No work item is in two of these synced work items, and no merge request is in two of them nor twice in one.
\* @checking
HoldEachThingOnce(someSyncedWorkItems) ==
    \A syncedWorkItem, otherSyncedWorkItem \in someSyncedWorkItems :
        /\ syncedWorkItem.workItem.id = otherSyncedWorkItem.workItem.id => syncedWorkItem = otherSyncedWorkItem
        /\ \A mergeRequest \in syncedWorkItem.mergeRequests, otherMergeRequest \in otherSyncedWorkItem.mergeRequests :
            mergeRequest.id = otherMergeRequest.id =>
                syncedWorkItem = otherSyncedWorkItem /\ mergeRequest = otherMergeRequest

\* A synced work item without the merge requests that were read, for whichever work item.
\* @checking
WithoutMergeRequestsOf(readingOfWorkItem, syncedWorkItem) ==
    [syncedWorkItem EXCEPT !.mergeRequests = {mergeRequest \in @ :
        \A readMergeRequest \in readingOfWorkItem.mergeRequests : readMergeRequest.id # mergeRequest.id}]

\* The synced work item kept once what was read about it is saved: the work item and its feature memberships are replaced, its new label changes are added, and its merge requests are added or replaced.
\* @code backend/crates/infrastructure/postgres/src/synced_work_item.rs::save
\* @code backend/crates/infrastructure/postgres/src/feature_membership.rs::replace_for_work_item
\* @code backend/crates/infrastructure/postgres/src/label_change.rs::insert_missing
\* @code backend/crates/infrastructure/postgres/src/merge_request.rs::upsert
SyncedWorkItemOnceSaved(readingOfWorkItem) ==
    LET known == {WithoutMergeRequestsOf(readingOfWorkItem, syncedWorkItem) : syncedWorkItem \in
            {anySyncedWorkItem \in syncedWorkItems : anySyncedWorkItem.workItem.id = readingOfWorkItem.workItem.id}}
    IN  [workItem |-> readingOfWorkItem.workItem,
         labelChanges |->
            UNION {syncedWorkItem.labelChanges : syncedWorkItem \in known} \cup readingOfWorkItem.labelChanges,
         mergeRequests |->
            UNION {syncedWorkItem.mergeRequests : syncedWorkItem \in known} \cup readingOfWorkItem.mergeRequests,
         featureMemberships |-> {[featureId |-> feature.id] : feature \in readingOfWorkItem.features}]

\* The other synced work items once what was read about one is saved: a merge request belongs to the work item it was last read with, so it leaves the one that held it.
\* @code backend/crates/infrastructure/postgres/src/merge_request.rs::upsert
OtherSyncedWorkItemsOnceSaved(readingOfWorkItem) ==
    {WithoutMergeRequestsOf(readingOfWorkItem, syncedWorkItem) : syncedWorkItem \in
        {anySyncedWorkItem \in syncedWorkItems : anySyncedWorkItem.workItem.id # readingOfWorkItem.workItem.id}}

\* The features kept once these are saved: one read without a state keeps the state it had.
\* @code backend/crates/infrastructure/postgres/src/feature.rs::upsert
FeaturesOnceSaved(readFeatures) ==
    LET known(readFeature) == {feature \in features : feature.id = readFeature.id}
        savedFeature(readFeature) ==
            IF readFeature.state = None /\ known(readFeature) # {}
            THEN CHOOSE feature \in known(readFeature) : TRUE
            ELSE readFeature
    IN  {feature \in features : \A readFeature \in readFeatures : readFeature.id # feature.id}
        \cup {savedFeature(readFeature) : readFeature \in readFeatures}
================================================================================
