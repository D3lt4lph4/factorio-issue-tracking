-------------------------- MODULE StartSyncRunInSteps --------------------------
(* Starting a sync run in two steps, the way a program does it: a caller       *)
(* looks, and later inserts. Between the two, the other caller can insert.     *)
EXTENDS BackEnd

CONSTANT GuardIsOn          \* TRUE: the insert itself refuses while a sync run is running.

VARIABLE stage              \* How far each caller has got: "start", "looked", "inserted" or "refused".

\* The owner twice on the sync button, or the owner and a program at its start.
Callers == {"A", "B"}

\* The state the model starts in, and no caller has done anything.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]

\* No sync run is running. The index of the database takes only one running sync run, so the insert of a second one fails.
\* @guard
\* @code backend/crates/infrastructure/postgres/migrations/0005_sync_run.sql::sync_run_one_running
\* @code backend/crates/infrastructure/postgres/src/repositories/sync_runs/sync_run.rs::start
\* @test backend/crates/back_end/tests/postgres_integration.rs::only_one_sync_run_runs_at_a_time
\* @test backend/crates/back_end/tests/postgres_integration.rs::of_two_starts_at_the_same_moment_one_starts_and_the_other_sees_it_running
NoSyncRunIsRunning == RunningSyncRuns = {}

\* Step 1: a caller looks, and sees that a sync run can start.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ NoSyncRunIsRunning
    /\ GitlabIsConfigured
    /\ FloorConfigurationIsSound
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED vars

\* Step 2: the caller that looked inserts a running sync run.
Insert(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => NoSyncRunIsRunning                   \* the guard, on the insert itself
    /\ \E newSyncRun \in SyncRun :
        /\ newSyncRun.state = "running"
        /\ \A syncRun \in syncRuns : syncRun.id < newSyncRun.id /\ syncRun.startedAt <= newSyncRun.startedAt
        /\ syncRuns' = syncRuns \cup {newSyncRun}
    /\ stage' = [stage EXCEPT ![caller] = "inserted"]
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab>>

\* Step 2, the other outcome: the guard is on and a sync run is running, so the insert is refused.
Refuse(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn
    /\ ~NoSyncRunIsRunning
    /\ stage' = [stage EXCEPT ![caller] = "refused"]
    /\ UNCHANGED vars

\* What the rest of the back end can do before, between and after the steps of the callers.
ActionBetweenSteps ==
    /\ ImportFirstConfiguration \/ SaveConfiguration \/ FailInterruptedSyncRuns \/ EndSyncRun
    /\ UNCHANGED stage

NextInSteps ==
    \/ \E caller \in Callers : Look(caller) \/ Insert(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage>>

\* Seen through the variables of the model, a step of a caller is the whole action StartSyncRun, or changes nothing.
StepsAreStartSyncRun == [][StartSyncRun \/ ActionBetweenSteps]_vars
================================================================================
