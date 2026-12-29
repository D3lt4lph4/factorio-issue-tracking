----------------------- MODULE SaveSyncedWorkItemInSteps -----------------------
(* Saving a work item read from GitLab in two steps, the way a program does    *)
(* it: a caller sees its sync run running, reads a work item from GitLab, and  *)
(* later saves it. Between the two, another program that starts can have       *)
(* marked the sync run as failed, and have started its own.                    *)
EXTENDS BackEnd

CONSTANT GuardIsOn          \* TRUE: the save refuses when the sync run is no longer running.

VARIABLES
    stage,                  \* How far each caller has got: "start", "looked", "saved" or "refused".
    syncRunIdOf             \* The id of the sync run each caller performs, none before it looked.

\* Two programs on one database, each performing a sync run.
Callers == {"A", "B"}

\* The state the model starts in, and no caller has done anything.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]
    /\ syncRunIdOf = [caller \in Callers |-> None]

\* The sync run this caller performs is still running. It is not enough that some sync run is: it can be that of another program, whose newer readings would be overwritten.
\* @guard
\* @covered_by OnlyOneCopyRuns In the program that performs it, the task that saves is the one that ends the sync run, after its last save. A program marks as failed only a sync run it is not performing, so only another one can mark this one before.
SyncRunIsStillRunning(caller) == \E syncRun \in RunningSyncRuns : syncRun.id = syncRunIdOf[caller]

\* Step 1: a caller sees a sync run running, which no other caller performs, and performs it.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ \E syncRun \in RunningSyncRuns :
        /\ \A otherCaller \in Callers : syncRunIdOf[otherCaller] # syncRun.id
        /\ syncRunIdOf' = [syncRunIdOf EXCEPT ![caller] = syncRun.id]
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED vars

\* Step 2: the caller saves a work item it read.
Save(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => SyncRunIsStillRunning(caller)        \* the guard, in the transaction of the save
    /\ \E readingOfWorkItem \in ReadingOfWorkItem :
        /\ HaveDifferentIds(readingOfWorkItem.mergeRequests)
        /\ HaveDifferentIds(readingOfWorkItem.features)
        /\ syncedWorkItems' =
            {syncedWorkItem \in syncedWorkItems : syncedWorkItem.workItem.id # readingOfWorkItem.workItem.id}
            \cup {SyncedWorkItemOnceSaved(readingOfWorkItem)}
        /\ features' = FeaturesOnceSaved(readingOfWorkItem.features)
    /\ stage' = [stage EXCEPT ![caller] = "saved"]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns, syncRunIdOf>>

\* Step 2, the other outcome: the guard is on and the sync run is no longer running, so the save is refused.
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
    \/ \E caller \in Callers : Look(caller) \/ Save(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage, syncRunIdOf>>

\* Seen through the variables of the model, a step of a caller is the whole action SaveSyncedWorkItem, or changes nothing.
StepsAreSaveSyncedWorkItem == [][SaveSyncedWorkItem \/ ActionBetweenSteps]_vars
================================================================================
