--------------------------- MODULE EndSyncRunInSteps ---------------------------
(* Ending a sync run in two steps, the way a program does it: a caller sees    *)
(* its sync run running, performs it, and later records how it ended. Between  *)
(* the two, another program can have marked it as failed. An end is recorded   *)
(* again when the database did not answer, though it may have kept it.         *)
EXTENDS BackEnd

CONSTANT GuardIsOn          \* TRUE: the end is recorded only on a sync run that is still running.

VARIABLES
    stage,                  \* How far each caller has got: "start", "looked", "ended" or "refused".
    syncRunIdOf             \* The id of the sync run each caller performs, none before it looked.

\* Two programs on one database, each performing a sync run.
Callers == {"A", "B"}

\* The state the model starts in, and no caller has done anything.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]
    /\ syncRunIdOf = [caller \in Callers |-> None]

\* The sync run this caller performs is still running.
\* @guard
\* @code backend/crates/infrastructure/postgres/src/repositories/sync_runs/sync_run.rs::finish_succeeded
\* @code backend/crates/infrastructure/postgres/src/repositories/sync_runs/sync_run.rs::finish_failed
\* @test backend/crates/back_end/tests/interrupted_sync_run.rs::of_a_success_and_a_failure_recorded_at_the_same_moment_the_first_stays
\* @test backend/crates/back_end/tests/interrupted_sync_run.rs::a_late_end_leaves_a_failed_run_as_it_is
SyncRunIsStillRunning(caller) == \E syncRun \in RunningSyncRuns : syncRun.id = syncRunIdOf[caller]

\* Step 1: a caller sees a sync run running, which no other caller performs, and performs it.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ \E syncRun \in RunningSyncRuns :
        /\ \A otherCaller \in Callers : syncRunIdOf[otherCaller] # syncRun.id
        /\ syncRunIdOf' = [syncRunIdOf EXCEPT ![caller] = syncRun.id]
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED vars

\* Step 2: the caller records that its sync run succeeded or failed.
RecordEnd(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => SyncRunIsStillRunning(caller)        \* the guard, on the update itself
    /\ \E syncRun \in syncRuns, endState \in {"succeeded", "failed"} :
        /\ syncRun.id = syncRunIdOf[caller]
        /\ syncRuns' = (syncRuns \ {syncRun}) \cup {[syncRun EXCEPT !.state = endState]}
    /\ stage' = [stage EXCEPT ![caller] = "ended"]
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab, syncRunIdOf>>

\* Step 2, the other outcome: the guard is on and the sync run is no longer running, so its end is refused.
Refuse(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn
    /\ ~SyncRunIsStillRunning(caller)
    /\ stage' = [stage EXCEPT ![caller] = "refused"]
    /\ UNCHANGED <<vars, syncRunIdOf>>

\* What the rest of the back end can do before, between and after the steps of the callers.
ActionBetweenSteps ==
    /\ ImportFirstConfiguration \/ StartSyncRun \/ FailInterruptedSyncRuns
    /\ UNCHANGED <<stage, syncRunIdOf>>

NextInSteps ==
    \/ \E caller \in Callers : Look(caller) \/ RecordEnd(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage, syncRunIdOf>>

\* Seen through the variables of the model, a step of a caller is the whole action EndSyncRun, or changes nothing.
StepsAreEndSyncRun == [][EndSyncRun \/ ActionBetweenSteps]_vars
================================================================================
