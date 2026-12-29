------------------------- MODULE WhatEventuallyHappens -------------------------
(* What must happen sooner or later, where an invariant says what is true at   *)
(* every moment. It is only true of a program that keeps going: the run that   *)
(* checks it says of what.                                                     *)
EXTENDS CopyingFromGitlab

\* Every sync run that starts ends one day, succeeded or failed: none stays running for ever, which would keep all others from starting.
\* @eventually
\* @test backend/crates/application/src/use_cases/processes/ask_for_sync_run.rs::a_run_whose_end_could_not_be_recorded_is_failed_and_the_next_one_runs
EverySyncRunEnds ==
    \A startedSyncRun \in SyncRun :
        startedSyncRun \in RunningSyncRuns
            ~> \E syncRun \in syncRuns : syncRun.id = startedSyncRun.id /\ syncRun.state # "running"
================================================================================
