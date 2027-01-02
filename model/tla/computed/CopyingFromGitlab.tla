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

\* The sync run that started last, whatever its state. None when no sync run ever started.
\* @code backend/crates/application/src/use_cases/queries/latest_sync_run.rs::latest_sync_run
\* @served owner
LatestSyncRun ==
    IF syncRuns = {}
    THEN None
    ELSE CHOOSE syncRun \in syncRuns : \A otherSyncRun \in syncRuns : otherSyncRun.id <= syncRun.id

\* The sync runs that succeeded.
\* @code backend/crates/domain/src/aggregates/sync_run/sync_state.rs::SyncState
SucceededSyncRuns == {syncRun \in syncRuns : syncRun.state = "succeeded"}

\* The sync run that started last among those that succeeded. None when no sync run succeeded.
\* @code backend/crates/application/src/use_cases/queries/last_succeeded_sync_run.rs::last_succeeded_sync_run
\* @served owner
LastSucceededSyncRun ==
    IF SucceededSyncRuns = {}
    THEN None
    ELSE CHOOSE syncRun \in SucceededSyncRuns :
            \A otherSyncRun \in SucceededSyncRuns : otherSyncRun.id <= syncRun.id

\* The sync runs that have not ended.
\* @code backend/crates/domain/src/aggregates/sync_run/sync_state.rs::SyncState
RunningSyncRuns == {syncRun \in syncRuns : syncRun.state = "running"}

\* A work item together with everything a sync run reads about it. It names its features with what GitLab says of them, where a synced work item keeps only its memberships.
\* @code backend/crates/domain/src/computed/copying_from_gitlab/reading_of_work_item.rs::ReadingOfWorkItem
ReadingOfWorkItem ==
    [workItem : WorkItem,
     labelChanges : SUBSET LabelChange,
     mergeRequests : SUBSET MergeRequest,
     features : SUBSET Feature]

\* No two of these things have the same id.
\* @checking
HaveDifferentIds(things) == \A thing, otherThing \in things : thing.id = otherThing.id => thing = otherThing

\* No work item is in two of these synced work items, and none of them holds a merge request twice. Two of them can hold the same merge request, each as it was when its own work item was last read.
\* @checking
HoldEachThingOnce(someSyncedWorkItems) ==
    /\ \A syncedWorkItem, otherSyncedWorkItem \in someSyncedWorkItems :
        syncedWorkItem.workItem.id = otherSyncedWorkItem.workItem.id => syncedWorkItem = otherSyncedWorkItem
    /\ \A syncedWorkItem \in someSyncedWorkItems : HaveDifferentIds(syncedWorkItem.mergeRequests)

\* The synced work item kept once what was read about it is saved: the work item and its feature memberships are replaced, its new label changes are added, and its merge requests are added or replaced.
\* @code backend/crates/domain/src/computed/copying_from_gitlab/synced_work_item_once_saved.rs::synced_work_item_once_saved
SyncedWorkItemOnceSaved(readingOfWorkItem) ==
    LET known ==
            {syncedWorkItem \in syncedWorkItems : syncedWorkItem.workItem.id = readingOfWorkItem.workItem.id}
        knownMergeRequests == UNION {syncedWorkItem.mergeRequests : syncedWorkItem \in known}
        mergeRequestsNotRead ==
            {mergeRequest \in knownMergeRequests :
                \A readMergeRequest \in readingOfWorkItem.mergeRequests : readMergeRequest.id # mergeRequest.id}
    IN  [workItem |-> readingOfWorkItem.workItem,
         labelChanges |->
            UNION {syncedWorkItem.labelChanges : syncedWorkItem \in known} \cup readingOfWorkItem.labelChanges,
         mergeRequests |-> mergeRequestsNotRead \cup readingOfWorkItem.mergeRequests,
         featureMemberships |-> {[featureId |-> feature.id] : feature \in readingOfWorkItem.features}]

\* The features kept once these are saved: one read without a state keeps the state it had.
\* @code backend/crates/domain/src/computed/copying_from_gitlab/features_once_saved.rs::features_once_saved
FeaturesOnceSaved(readFeatures) ==
    LET known(readFeature) == {feature \in features : feature.id = readFeature.id}
        savedFeature(readFeature) ==
            IF readFeature.state = None /\ known(readFeature) # {}
            THEN CHOOSE feature \in known(readFeature) : TRUE
            ELSE readFeature
    IN  {feature \in features : \A readFeature \in readFeatures : readFeature.id # feature.id}
        \cup {savedFeature(readFeature) : readFeature \in readFeatures}
================================================================================
