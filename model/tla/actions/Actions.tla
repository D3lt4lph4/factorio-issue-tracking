-------------------------------- MODULE Actions --------------------------------
(* The ways the state changes.                                                 *)
EXTENDS ChecksOfConfiguration, CopyingFromGitlab, DeclaredRulesOnTexts

\* The owner can write any configuration; a run of TLC puts a few in this place.
\* @checking
ConfigurationsThatCanBeWritten == FloorConfiguration

\* The made-up work items can make any floor; a run of TLC puts a few in this place.
\* @checking
FloorsThatCanBeMadeUp == SyncedFloor

\* Nothing was ever saved, read or started.
Init ==
    /\ floorConfiguration = None
    /\ syncedFloor = [workItems |-> {}, labelChanges |-> {}, mergeRequests |-> {}, features |-> {},
                      featureMemberships |-> {}]
    /\ lastReadingsOfGitlab = {}
    /\ syncRuns = {}

\* At its start, the program saves the configuration written in the file `factory.yaml`. No configuration was ever saved, and the one in the file passes every check.
\* @code backend/crates/api/src/stored_or_imported_configuration.rs::imported_configuration
ImportFirstConfiguration ==
    /\ floorConfiguration = None
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedFloor, lastReadingsOfGitlab, syncRuns>>

\* At its start, the program puts in force the newest configuration rewritten the way this version writes it, and saves it when it has no fault. The newest configuration was written by an earlier version of the program.
\* @code backend/crates/api/src/stored_or_imported_configuration.rs::configuration_of_this_version
ConvertEarlierConfiguration ==
    /\ floorConfiguration # None
    /\ ConvertedToThisVersion(floorConfiguration) # floorConfiguration
    /\ floorConfiguration' = ConvertedToThisVersion(floorConfiguration)
    /\ floorConfiguration' \in FloorConfiguration
    /\ UNCHANGED <<syncedFloor, lastReadingsOfGitlab, syncRuns>>

\* The owner replaces the floor configuration. Every check of the configuration passes.
\* @code backend/crates/api/src/route/save_floor_configuration.rs::save_floor_configuration
SaveConfiguration ==
    /\ floorConfiguration # None
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedFloor, lastReadingsOfGitlab, syncRuns>>

\* The program at its start, or the owner with the sync button, starts copying from GitLab. No sync run is running, the address and the token of GitLab are set, and the configuration in force has no fault.
\* @code backend/crates/api/src/route/start_sync.rs::start_sync
\* @code backend/crates/api/src/sync_in_background.rs::sync_in_background
\* @code backend/crates/store/src/sync_run.rs::start
StartSyncRun ==
    /\ RunningSyncRuns = {}
    /\ GitlabIsConfigured
    /\ FloorConfigurationIsSound
    /\ \E newSyncRun \in SyncRun :
        /\ newSyncRun.state = "running"
        /\ \A syncRun \in syncRuns : syncRun.id < newSyncRun.id /\ syncRun.startedAt <= newSyncRun.startedAt
        /\ syncRuns' = syncRuns \cup {newSyncRun}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, lastReadingsOfGitlab>>

\* The running sync run replaces one work item and its features by what GitLab says now, adds its new label changes, and adds or replaces its merge requests. A sync run is running and has read the work item from GitLab.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
\* @code backend/crates/store/src/synced_work_item.rs::save
SaveSyncedWorkItem ==
    /\ RunningSyncRuns # {}
    /\ \E syncedWorkItem \in SyncedWorkItem :
        LET workItem == syncedWorkItem.workItem
        IN  /\ \A labelChange \in syncedWorkItem.labelChanges : labelChange.workItemId = workItem.id
            /\ \A mergeRequest \in syncedWorkItem.mergeRequests : mergeRequest.workItemId = workItem.id
            /\ HaveDifferentIds(syncedWorkItem.features)
            /\ HaveDifferentIds(syncedWorkItem.mergeRequests)
            /\ syncedFloor' =
                    [workItems |-> {known \in syncedFloor.workItems : known.id # workItem.id} \cup {workItem},
                     labelChanges |-> syncedFloor.labelChanges \cup syncedWorkItem.labelChanges,
                     mergeRequests |-> MergeRequestsOnceSaved(syncedWorkItem.mergeRequests),
                     features |-> FeaturesOnceSaved(syncedWorkItem.features),
                     featureMemberships |->
                        {known \in syncedFloor.featureMemberships : known.workItemId # workItem.id}
                        \cup {[workItemId |-> workItem.id, featureId |-> feature.id] :
                            feature \in syncedWorkItem.features}]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes which features are open and closes all the others. A sync run is running, has saved every work item it read, and could ask GitLab for the list of open features.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
\* @code backend/crates/store/src/feature.rs::save_open
SaveOpenFeatures ==
    /\ RunningSyncRuns # {}
    /\ \E openFeatures \in SUBSET {feature \in Feature : feature.state = "opened"} :
        syncedFloor' = [syncedFloor EXCEPT !.features =
            openFeatures \cup {[known EXCEPT !.state = "closed"] : known \in
                {feature \in syncedFloor.features :
                    \A openFeature \in openFeatures : openFeature.id # feature.id}}]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes, for one group or project, that it was read up to the start of the run. A sync run is running and has saved everything it read.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
\* @code backend/crates/store/src/gitlab_scope_part.rs::save_last_read_at
NoteReadingOfGitlab ==
    /\ \E syncRun \in RunningSyncRuns, readPart \in GitlabScopePart :
        lastReadingsOfGitlab' =
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart # readPart}
            \cup {[gitlabScopePart |-> readPart, lastReadAt |-> syncRun.startedAt]}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, syncRuns>>

\* The running sync run becomes succeeded, with what it counted, or failed, with the reason. A sync run is running and has saved everything, or could not go on.
\* @code backend/crates/sync/src/run_sync.rs::run_sync
\* @code backend/crates/store/src/sync_run.rs::finish_succeeded
\* @code backend/crates/store/src/sync_run.rs::finish_failed
EndSyncRun ==
    /\ \E syncRun \in RunningSyncRuns, endState \in {"succeeded", "failed"} :
        syncRuns' = (syncRuns \ {syncRun}) \cup {[syncRun EXCEPT !.state = endState]}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, lastReadingsOfGitlab>>

\* At its start, the program marks as failed any sync run still noted as running, since it stopped with the program.
\* @code backend/crates/store/src/sync_run.rs::fail_interrupted
FailInterruptedSyncRuns ==
    /\ RunningSyncRuns # {}
    /\ syncRuns' = (syncRuns \ RunningSyncRuns)
            \cup {[syncRun EXCEPT !.state = "failed"] : syncRun \in RunningSyncRuns}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, lastReadingsOfGitlab>>

\* At its start, when asked to, the program saves made-up work items to show the floor without GitLab. No work item is stored, and the configuration in force has no fault.
\* @code backend/crates/api/src/seed_sample_work_items.rs::seed_sample_work_items
FillWithSampleWorkItems ==
    /\ syncedFloor.workItems = {}
    /\ FloorConfigurationIsSound
    /\ \E sampleFloor \in FloorsThatCanBeMadeUp :
        /\ HaveDifferentIds(sampleFloor.workItems)
        /\ HaveDifferentIds(sampleFloor.mergeRequests)
        /\ HaveDifferentIds(sampleFloor.features)
        /\ PointsOnlyWithinItself(sampleFloor)
        /\ syncedFloor' =
                [workItems |-> sampleFloor.workItems,
                 labelChanges |-> syncedFloor.labelChanges \cup sampleFloor.labelChanges,
                 mergeRequests |-> MergeRequestsOnceSaved(sampleFloor.mergeRequests),
                 features |-> FeaturesOnceSaved(sampleFloor.features),
                 featureMemberships |-> syncedFloor.featureMemberships \cup sampleFloor.featureMemberships]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The only ways the state changes.
Next ==
    \/ ImportFirstConfiguration
    \/ ConvertEarlierConfiguration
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
