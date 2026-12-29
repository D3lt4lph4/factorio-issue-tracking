-------------- MODULE SmallWorldOfFailInterruptedSyncRunsInSteps ---------------
(* Where TLC starts to try FailInterruptedSyncRuns in steps, and to see        *)
(* whether every sync run ends.                                                *)
EXTENDS SmallWorld, FailInterruptedSyncRunsInSteps

\* The program does not perform a sync run for ever: it ends it, or leaves it unended. Which of the two is not promised.
\* @checking
NoSyncRunIsPerformedForEver == WF_<<vars, stage, performedSyncRunId>>(EndPerformed \/ LeaveUnended)

\* Somebody asks for a sync again, one day, whenever a sync run is left unended: the owner, or a program at its start.
\* @checking
ASyncIsAskedForAgain ==
    \A caller \in Callers : WF_<<vars, stage, performedSyncRunId>>(Look(caller)) /\ WF_<<vars, stage, performedSyncRunId>>(Fail(caller))

\* @checking
SpecWhenAskedAgain == SpecInSteps /\ NoSyncRunIsPerformedForEver /\ ASyncIsAskedForAgain

\* As the program was once: asking for a sync marks no sync run as failed, and nothing else does while the program runs.
\* @checking
SpecWithoutFailing ==
    /\ InitInSteps
    /\ [][ActionBetweenSteps]_<<vars, stage, performedSyncRunId>>
    /\ NoSyncRunIsPerformedForEver
================================================================================
