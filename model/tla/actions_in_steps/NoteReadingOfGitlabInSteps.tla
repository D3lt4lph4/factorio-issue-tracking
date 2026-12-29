---------------------- MODULE NoteReadingOfGitlabInSteps -----------------------
(* Noting that a group or project was read, in two steps, the way a program    *)
(* does it: a caller sees its sync run running, reads and saves everything,    *)
(* and later notes the reading. Between the two, another program that starts   *)
(* can have marked the sync run as failed, and have started its own.           *)
EXTENDS BackEnd

CONSTANT GuardIsOn          \* TRUE: the note refuses when the sync run is no longer running.

VARIABLES
    stage,                  \* How far each caller has got: "start", "looked", "noted" or "refused".
    syncRunIdOf             \* The id of the sync run each caller performs, none before it looked.

\* Two programs on one database, each performing a sync run.
Callers == {"A", "B"}

\* The state the model starts in, and no caller has done anything.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]
    /\ syncRunIdOf = [caller \in Callers |-> None]

\* The sync run this caller performs is still running. It is not enough that some sync run is: what is noted is the start of this one.
\* @guard
\* @covered_by OnlyOneCopyRuns In the program that performs it, the task that notes is the one that ends the sync run, after its last note. A program marks as failed only a sync run it is not performing, so only another one can mark this one before.
SyncRunIsStillRunning(caller) == \E syncRun \in RunningSyncRuns : syncRun.id = syncRunIdOf[caller]

\* Step 1: a caller sees a sync run running, which no other caller performs, and performs it.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ \E syncRun \in RunningSyncRuns :
        /\ \A otherCaller \in Callers : syncRunIdOf[otherCaller] # syncRun.id
        /\ syncRunIdOf' = [syncRunIdOf EXCEPT ![caller] = syncRun.id]
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED vars

\* Step 2: the caller notes that a group or project was read up to the start of its sync run.
Note(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => SyncRunIsStillRunning(caller)        \* the guard, in the transaction of the note
    /\ \E syncRun \in syncRuns, readPart \in GitlabScopePart :
        /\ syncRun.id = syncRunIdOf[caller]
        /\ lastReadingsOfGitlab' =
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart # readPart}
            \cup {[gitlabScopePart |-> readPart, lastReadAt |-> syncRun.startedAt]}
    /\ stage' = [stage EXCEPT ![caller] = "noted"]
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, features, syncRuns, syncRunIdOf>>

\* Step 2, the other outcome: the guard is on and the sync run is no longer running, so the note is refused.
Refuse(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn
    /\ ~SyncRunIsStillRunning(caller)
    /\ stage' = [stage EXCEPT ![caller] = "refused"]
    /\ UNCHANGED <<vars, syncRunIdOf>>

\* What the rest of the back end can do before, between and after the steps of the callers.
ActionBetweenSteps ==
    /\ ImportFirstConfiguration \/ StartSyncRun \/ FailInterruptedSyncRuns \/ EndSyncRun
    /\ UNCHANGED <<stage, syncRunIdOf>>

NextInSteps ==
    \/ \E caller \in Callers : Look(caller) \/ Note(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage, syncRunIdOf>>

\* Seen through the variables of the model, a step of a caller is the whole action NoteReadingOfGitlab, or changes nothing.
StepsAreNoteReadingOfGitlab == [][NoteReadingOfGitlab \/ ActionBetweenSteps]_vars
================================================================================
