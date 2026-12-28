-------------------------------- MODULE Actions --------------------------------
(* The ways the state changes.                                                 *)
EXTENDS ChecksOfConfiguration, CopyingFromGitlab

\* The owner can write any configuration; a run of TLC puts a few in this place.
\* @checking
ConfigurationsThatCanBeWritten == FloorConfiguration

\* The made-up work items can make any floor; a run of TLC puts a few in this place.
\* @checking
FloorsThatCanBeMadeUp == [syncedWorkItems : SUBSET SyncedWorkItem, features : SUBSET Feature]

\* Nothing was ever saved, read or started.
Init ==
    /\ floorConfiguration = None
    /\ syncedWorkItems = {}
    /\ features = {}
    /\ lastReadingsOfGitlab = {}
    /\ syncRuns = {}

\* At its start, the program saves the configuration written in the file `factory.yaml`. No configuration was ever saved, and the one in the file passes every check.
\* @code backend/crates/application/src/commands/import_first_configuration.rs::import_first_configuration
ImportFirstConfiguration ==
    /\ floorConfiguration = None
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedWorkItems, features, lastReadingsOfGitlab, syncRuns>>

\* The owner replaces the floor configuration. Every check of the configuration passes.
\* @code backend/crates/application/src/commands/save_configuration.rs::save_configuration
SaveConfiguration ==
    /\ floorConfiguration # None
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedWorkItems, features, lastReadingsOfGitlab, syncRuns>>

\* The program at its start, or the owner with the sync button, starts copying from GitLab. No sync run is running, the address and the token of GitLab are set, and the configuration in force has no fault.
\* @code backend/crates/application/src/commands/start_sync_run.rs::start_sync_run
\* @code backend/crates/interface/src/http/route/start_sync.rs::start_sync
\* @code backend/crates/interface/src/jobs/sync_task.rs::sync_in_background
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::start
StartSyncRun ==
    /\ RunningSyncRuns = {}
    /\ GitlabIsConfigured
    /\ FloorConfigurationIsSound
    /\ \E newSyncRun \in SyncRun :
        /\ newSyncRun.state = "running"
        /\ \A syncRun \in syncRuns : syncRun.id < newSyncRun.id /\ syncRun.startedAt <= newSyncRun.startedAt
        /\ syncRuns' = syncRuns \cup {newSyncRun}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab>>

\* The running sync run replaces one synced work item: its work item and its feature memberships become what GitLab says now, its new label changes are added, and its merge requests are added or replaced. Saved with it as one: each feature it names, and the synced work item that held one of its merge requests until then. A sync run is running and has read the work item from GitLab.
\* @code backend/crates/application/src/commands/save_synced_work_item.rs::save_synced_work_item
\* @code backend/crates/application/src/perform_sync_run.rs::read_and_save
\* @code backend/crates/infrastructure/postgres/src/synced_work_item.rs::save
SaveSyncedWorkItem ==
    /\ RunningSyncRuns # {}
    /\ \E readingOfWorkItem \in ReadingOfWorkItem :
        /\ HaveDifferentIds(readingOfWorkItem.mergeRequests)
        /\ HaveDifferentIds(readingOfWorkItem.features)
        /\ syncedWorkItems' =
                OtherSyncedWorkItemsOnceSaved(readingOfWorkItem) \cup {SyncedWorkItemOnceSaved(readingOfWorkItem)}
        /\ features' = FeaturesOnceSaved(readingOfWorkItem.features)
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes which features are open and closes all the others. A sync run is running, has saved every work item it read, and could ask GitLab for the list of open features.
\* @code backend/crates/application/src/commands/save_open_features.rs::save_open_features
\* @code backend/crates/application/src/perform_sync_run.rs::read_and_save
\* @code backend/crates/infrastructure/postgres/src/feature.rs::save_open
SaveOpenFeatures ==
    /\ RunningSyncRuns # {}
    /\ \E openFeatures \in SUBSET {feature \in Feature : feature.state = "opened"} :
        features' = openFeatures \cup {[known EXCEPT !.state = "closed"] : known \in
            {feature \in features : \A openFeature \in openFeatures : openFeature.id # feature.id}}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes, for one group or project, that it was read up to the start of the run. A sync run is running and has saved everything it read.
\* @code backend/crates/application/src/commands/note_reading_of_gitlab.rs::note_reading_of_gitlab
\* @code backend/crates/application/src/perform_sync_run.rs::read_and_save
\* @code backend/crates/infrastructure/postgres/src/gitlab_scope_part.rs::save_last_read_at
NoteReadingOfGitlab ==
    /\ \E syncRun \in RunningSyncRuns, readPart \in GitlabScopePart :
        lastReadingsOfGitlab' =
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart # readPart}
            \cup {[gitlabScopePart |-> readPart, lastReadAt |-> syncRun.startedAt]}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, syncRuns>>

\* The running sync run becomes succeeded, with what it counted, or failed, with the reason. A sync run is running and has saved everything, or could not go on.
\* @code backend/crates/application/src/commands/end_sync_run.rs::end_sync_run
\* @code backend/crates/application/src/perform_sync_run.rs::perform_sync_run
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::finish_succeeded
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::finish_failed
EndSyncRun ==
    /\ \E syncRun \in RunningSyncRuns, endState \in {"succeeded", "failed"} :
        syncRuns' = (syncRuns \ {syncRun}) \cup {[syncRun EXCEPT !.state = endState]}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab>>

\* At its start, the program marks as failed any sync run still noted as running, since it stopped with the program.
\* @code backend/crates/application/src/commands/fail_interrupted_sync_runs.rs::fail_interrupted_sync_runs
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::fail_interrupted
FailInterruptedSyncRuns ==
    /\ RunningSyncRuns # {}
    /\ syncRuns' = (syncRuns \ RunningSyncRuns)
            \cup {[syncRun EXCEPT !.state = "failed"] : syncRun \in RunningSyncRuns}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab>>

\* At its start, when asked to, the program saves made-up work items to show the floor without GitLab. No work item is stored, and the configuration in force has no fault.
\* @code backend/crates/application/src/commands/fill_with_sample_work_items.rs::fill_with_sample_work_items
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

\* The only ways the state changes.
Next ==
    \/ ImportFirstConfiguration
    \/ SaveConfiguration
    \/ StartSyncRun
    \/ SaveSyncedWorkItem
    \/ SaveOpenFeatures
    \/ NoteReadingOfGitlab
    \/ EndSyncRun
    \/ FailInterruptedSyncRuns
    \/ FillWithSampleWorkItems

Spec == Init /\ [][Next]_vars
================================================================================
