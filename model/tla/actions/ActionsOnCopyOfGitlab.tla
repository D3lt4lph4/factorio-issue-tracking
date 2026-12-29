------------------------- MODULE ActionsOnCopyOfGitlab -------------------------
(* The ways the copy of GitLab changes.                                        *)
EXTENDS ChecksOfConfiguration, CopyingFromGitlab

\* The made-up work items can make any floor; a run of TLC puts a few in this place.
\* @checking
FloorsThatCanBeMadeUp == [syncedWorkItems : SUBSET SyncedWorkItem, features : SUBSET Feature]

\* The running sync run replaces one synced work item: its work item and its feature memberships become what GitLab says now, its new label changes are added, and its merge requests are added or replaced. Saved with it as one: each feature it names. No other synced work item changes. A sync run is running and has read the work item from GitLab.
\* @code backend/crates/application/src/use_cases/commands/copy_of_gitlab/save_synced_work_item.rs::save_synced_work_item
\* @code backend/crates/application/src/use_cases/processes/ask_for_sync_run/perform_sync_run.rs::read_and_save
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/synced_work_item.rs::save
\* @actor program
SaveSyncedWorkItem ==
    /\ RunningSyncRuns # {}
    /\ \E readingOfWorkItem \in ReadingOfWorkItem :
        /\ HaveDifferentIds(readingOfWorkItem.mergeRequests)
        /\ HaveDifferentIds(readingOfWorkItem.features)
        /\ syncedWorkItems' =
            {syncedWorkItem \in syncedWorkItems : syncedWorkItem.workItem.id # readingOfWorkItem.workItem.id}
            \cup {SyncedWorkItemOnceSaved(readingOfWorkItem)}
        /\ features' = FeaturesOnceSaved(readingOfWorkItem.features)
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes which features are open and closes all the others. A sync run is running, has saved every work item it read, and could ask GitLab for the list of open features.
\* @code backend/crates/application/src/use_cases/commands/copy_of_gitlab/save_open_features.rs::save_open_features
\* @code backend/crates/application/src/use_cases/processes/ask_for_sync_run/perform_sync_run.rs::read_and_save
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/feature.rs::save_open
\* @actor program
SaveOpenFeatures ==
    /\ RunningSyncRuns # {}
    /\ \E openFeatures \in SUBSET {feature \in Feature : feature.state = "opened"} :
        features' = openFeatures \cup {[known EXCEPT !.state = "closed"] : known \in
            {feature \in features : \A openFeature \in openFeatures : openFeature.id # feature.id}}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes, for one group or project, that it was read up to the start of the run. A sync run is running and has saved everything it read.
\* @code backend/crates/application/src/use_cases/commands/copy_of_gitlab/note_reading_of_gitlab.rs::note_reading_of_gitlab
\* @code backend/crates/application/src/use_cases/processes/ask_for_sync_run/perform_sync_run.rs::read_and_save
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/gitlab_scope_part.rs::save_last_read_at
\* @actor program
NoteReadingOfGitlab ==
    /\ \E syncRun \in RunningSyncRuns, readPart \in GitlabScopePart :
        lastReadingsOfGitlab' =
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart # readPart}
            \cup {[gitlabScopePart |-> readPart, lastReadAt |-> syncRun.startedAt]}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, syncRuns>>

\* At its start, when asked to, the program saves made-up work items to show the floor without GitLab. No work item is stored, and the configuration in force has no fault.
\* @code backend/crates/application/src/use_cases/commands/copy_of_gitlab/fill_with_sample_work_items.rs::fill_with_sample_work_items
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/synced_work_item.rs::none_is_stored
\* @actor program
FillWithSampleWorkItems ==
    /\ syncedWorkItems = {}
    /\ FloorConfigurationIsSound
    /\ \E sampleFloor \in FloorsThatCanBeMadeUp :
        /\ HoldEachThingOnce(sampleFloor.syncedWorkItems)
        /\ HaveDifferentIds(sampleFloor.features)
        /\ \A syncedWorkItem \in sampleFloor.syncedWorkItems :
            \A featureMembership \in syncedWorkItem.featureMemberships :
                \E feature \in sampleFloor.features : feature.id = featureMembership.featureId
        /\ syncedWorkItems' = sampleFloor.syncedWorkItems
        /\ features' = FeaturesOnceSaved(sampleFloor.features)
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

================================================================================
