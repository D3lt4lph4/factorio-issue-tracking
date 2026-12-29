------------------------ MODULE SaveOpenFeaturesInSteps ------------------------
(* Noting which features are open in two steps, the way a program does it: a   *)
(* caller sees its sync run running, asks GitLab for the open features, and    *)
(* later saves the list. Between the two, another program that starts can have *)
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

\* The sync run this caller performs is still running. It is not enough that some sync run is: it can be that of another program, whose newer list would be overwritten.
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

\* Step 2: the caller saves the open features it was told of, and closes all the others.
Save(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => SyncRunIsStillRunning(caller)        \* the guard, in the transaction of the save
    /\ \E openFeatures \in SUBSET {feature \in Feature : feature.state = "opened"} :
        features' = openFeatures \cup {[known EXCEPT !.state = "closed"] : known \in
            {feature \in features : \A openFeature \in openFeatures : openFeature.id # feature.id}}
    /\ stage' = [stage EXCEPT ![caller] = "saved"]
    /\ UNCHANGED <<floorConfiguration, syncedWorkItems, lastReadingsOfGitlab, syncRuns, syncRunIdOf>>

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

\* Seen through the variables of the model, a step of a caller is the whole action SaveOpenFeatures, or changes nothing.
StepsAreSaveOpenFeatures == [][SaveOpenFeatures \/ ActionBetweenSteps]_vars
================================================================================
