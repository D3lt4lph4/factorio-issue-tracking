-------------------- MODULE FailInterruptedSyncRunsInSteps ---------------------
(* Marking the interrupted sync runs as failed in two steps, the way a program *)
(* does it when a sync is asked for: a caller sees that the program performs   *)
(* none, and later marks those still noted as running. Between the two,        *)
(* another caller can start one, which the program then performs.              *)
EXTENDS BackEnd

CONSTANT GuardIsOn          \* TRUE: the marking itself is refused while the program performs a sync run.

VARIABLES
    stage,                  \* How far each caller has got: "start" or "looked".
    performedSyncRunId      \* The id of the sync run the program is performing, none when it performs none. Only the memory of the program holds it: it is gone when the program stops.

\* The owner twice on the sync button, or the owner and a program at its start.
Callers == {"A", "B"}

\* The state the model starts in: no caller has done anything, and the program performs no sync run.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]
    /\ performedSyncRunId = None

\* The program performs no sync run, so one noted as running is interrupted: nobody will end it.
\* @guard
\* @code backend/crates/application/src/performed_sync_run.rs::PerformedSyncRun
\* @code backend/crates/application/src/use_cases/processes/ask_for_sync_run.rs::ask_for_sync_run
\* @test backend/crates/application/src/use_cases/processes/ask_for_sync_run.rs::of_two_callers_that_find_an_interrupted_run_one_starts_a_run_and_the_other_sees_it_running
\* @test backend/crates/application/src/use_cases/processes/ask_for_sync_run.rs::a_run_that_the_program_performs_is_not_failed_when_a_sync_is_asked_for
NoSyncRunIsPerformed == performedSyncRunId = None

\* Step 1: a caller sees a sync run noted as running that the program does not perform.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ RunningSyncRuns # {}
    /\ NoSyncRunIsPerformed
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED <<vars, performedSyncRunId>>

\* Step 2: the caller that looked marks as failed the sync runs noted as running.
Fail(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => NoSyncRunIsPerformed                 \* the guard, on the marking itself
    /\ RunningSyncRuns # {}
    /\ syncRuns' = (syncRuns \ RunningSyncRuns)
            \cup {[syncRun EXCEPT !.state = "failed"] : syncRun \in RunningSyncRuns}
    /\ stage' = [stage EXCEPT ![caller] = "start"]
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab, performedSyncRunId>>

\* Step 2, the other outcome: the sync run seen is ended already, or the guard is on and the program performs another one.
Refuse(caller) ==
    /\ stage[caller] = "looked"
    /\ RunningSyncRuns = {} \/ (GuardIsOn /\ ~NoSyncRunIsPerformed)
    /\ stage' = [stage EXCEPT ![caller] = "start"]
    /\ UNCHANGED <<vars, performedSyncRunId>>

\* The program starts a sync run, and performs it from then on.
StartAndPerform ==
    /\ StartSyncRun
    /\ performedSyncRunId' = (CHOOSE syncRun \in syncRuns' : syncRun.state = "running").id
    /\ UNCHANGED stage

\* The program ends the sync run it performs, and performs none any more.
EndPerformed ==
    /\ \E syncRun \in RunningSyncRuns : syncRun.id = performedSyncRunId
    /\ EndSyncRun
    /\ performedSyncRunId' = None
    /\ UNCHANGED stage

\* The program performs its sync run no more, and its end is not recorded: the program stopped, or the database could not be reached at any try.
LeaveUnended ==
    /\ performedSyncRunId # None
    /\ performedSyncRunId' = None
    /\ UNCHANGED <<vars, stage>>

\* What the rest of the back end can do before, between and after the steps of the callers.
ActionBetweenSteps ==
    \/ (ImportFirstConfiguration \/ SaveConfiguration) /\ UNCHANGED <<stage, performedSyncRunId>>
    \/ StartAndPerform
    \/ EndPerformed
    \/ LeaveUnended

NextInSteps ==
    \/ \E caller \in Callers : Look(caller) \/ Fail(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage, performedSyncRunId>>

\* The sync run that the program performs is noted as running: nobody marks it as failed meanwhile.
\* @invariant
\* @test backend/crates/application/src/use_cases/processes/ask_for_sync_run.rs::a_run_that_the_program_performs_is_not_failed_when_a_sync_is_asked_for
PerformedSyncRunIsRunning ==
    performedSyncRunId # None => \E syncRun \in RunningSyncRuns : syncRun.id = performedSyncRunId

\* Seen through the variables of the model, a step of a caller is the whole action FailInterruptedSyncRuns, or changes nothing.
StepsAreFailInterruptedSyncRuns == [][FailInterruptedSyncRuns \/ ActionBetweenSteps]_vars
================================================================================
