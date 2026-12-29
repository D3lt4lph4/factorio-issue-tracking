--------------------------- MODULE ActionsOnSyncRuns ---------------------------
(* The ways the sync runs change.                                              *)
EXTENDS ChecksOfConfiguration, CopyingFromGitlab

\* The program at its start, or the owner with the sync button, starts copying from GitLab. No sync run is running, the address and the token of GitLab are set, and the configuration in force has no fault.
\* @code backend/crates/application/src/use_cases/commands/sync_runs/start_sync_run.rs::start_sync_run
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

\* The running sync run becomes succeeded, with what it counted, or failed, with the reason. A sync run is running and has saved everything, or could not go on.
\* @code backend/crates/application/src/use_cases/commands/sync_runs/end_sync_run.rs::end_sync_run
\* @code backend/crates/application/src/use_cases/processes/perform_sync_run.rs::perform_sync_run
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::finish_succeeded
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::finish_failed
EndSyncRun ==
    /\ \E syncRun \in RunningSyncRuns, endState \in {"succeeded", "failed"} :
        syncRuns' = (syncRuns \ {syncRun}) \cup {[syncRun EXCEPT !.state = endState]}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab>>

\* At its start, the program marks as failed any sync run still noted as running, since it stopped with the program.
\* @code backend/crates/application/src/use_cases/commands/sync_runs/fail_interrupted_sync_runs.rs::fail_interrupted_sync_runs
\* @code backend/crates/infrastructure/postgres/src/sync_run.rs::fail_interrupted
\* @one_step There is no look to come before it: one statement finds the running sync runs and marks them, and marks nothing when there is none.
FailInterruptedSyncRuns ==
    /\ RunningSyncRuns # {}
    /\ syncRuns' = (syncRuns \ RunningSyncRuns)
            \cup {[syncRun EXCEPT !.state = "failed"] : syncRun \in RunningSyncRuns}
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab>>

================================================================================
