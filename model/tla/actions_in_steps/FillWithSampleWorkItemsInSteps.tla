-------------------- MODULE FillWithSampleWorkItemsInSteps ---------------------
(* Filling an empty database with made-up work items in steps, the way a       *)
(* program does it at its start: it looks whether a work item is stored, and   *)
(* later saves. Two things can go wrong: another program saves work items      *)
(* between the two; and a program that saves the made-up work items one by one *)
(* stops before the last, and the next start finds the database no longer      *)
(* empty and leaves it so.                                                     *)
EXTENDS BackEnd

CONSTANTS
    GuardIsOn,              \* TRUE: the save itself refuses when a work item is stored.
    IsOneTransaction        \* TRUE: all the made-up work items are saved together. FALSE: one by one, as the code once did.

VARIABLE stage              \* How far each caller has got: "start", "looked", "saving", "saved" or "refused".

\* Two programs that start on one database.
Callers == {"A", "B"}

\* The state the model starts in, and no caller has done anything.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]

\* No work item is stored. The save first locks the table of the work items, looks and saves in one transaction, so that a second save waits and then sees the first.
\* @guard
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/synced_work_item.rs::none_is_stored
\* @test backend/crates/back_end/tests/fill_with_sample_work_items.rs::of_two_fills_at_the_same_moment_only_one_saves
NoWorkItemIsStored == syncedWorkItems = {}

\* The made-up floors that hold together: each thing once, and no membership in a feature that is not there.
\* @checking
SoundSampleFloors ==
    {sampleFloor \in FloorsThatCanBeMadeUp :
        /\ HoldEachThingOnce(sampleFloor.syncedWorkItems)
        /\ HaveDifferentIds(sampleFloor.features)
        /\ \A syncedWorkItem \in sampleFloor.syncedWorkItems :
            \A featureMembership \in syncedWorkItem.featureMemberships :
                \E feature \in sampleFloor.features : feature.id = featureMembership.featureId}

\* Step 1: a caller looks, and sees that no work item is stored.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ NoWorkItemIsStored
    /\ FloorConfigurationIsSound
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED vars

\* Step 2: the caller that looked saves all its made-up work items together, beside those that are stored.
SaveAll(caller) ==
    /\ stage[caller] = "looked"
    /\ IsOneTransaction
    /\ GuardIsOn => NoWorkItemIsStored                   \* the guard, in the transaction of the save
    /\ \E sampleFloor \in SoundSampleFloors :
        /\ syncedWorkItems' = syncedWorkItems \cup sampleFloor.syncedWorkItems
        /\ features' = FeaturesOnceSaved(sampleFloor.features)
    /\ stage' = [stage EXCEPT ![caller] = "saved"]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* Step 2 without one transaction: the caller saves one of its made-up work items, with the features it names. Only the first save can ask that none is stored.
SaveOne(caller) ==
    /\ stage[caller] \in {"looked", "saving"}
    /\ ~IsOneTransaction
    /\ (GuardIsOn /\ stage[caller] = "looked") => NoWorkItemIsStored
    /\ \E sampleFloor \in SoundSampleFloors : \E madeUpWorkItem \in sampleFloor.syncedWorkItems \ syncedWorkItems :
        /\ syncedWorkItems' = syncedWorkItems \cup {madeUpWorkItem}
        /\ features' = FeaturesOnceSaved({feature \in sampleFloor.features :
                [featureId |-> feature.id] \in madeUpWorkItem.featureMemberships})
    /\ stage' = [stage EXCEPT ![caller] = "saving"]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* Step 2, the other outcome: the guard is on and a work item is stored, so nothing is saved.
Refuse(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn
    /\ ~NoWorkItemIsStored
    /\ stage' = [stage EXCEPT ![caller] = "refused"]
    /\ UNCHANGED vars

\* What the rest of the back end can do before, between and after the steps of the callers.
ActionBetweenSteps ==
    /\ ImportFirstConfiguration \/ StartSyncRun \/ SaveSyncedWorkItem
    /\ UNCHANGED stage

NextInSteps ==
    \/ \E caller \in Callers : Look(caller) \/ SaveAll(caller) \/ SaveOne(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage>>

\* Seen through the variables of the model, a step of a caller is the whole action FillWithSampleWorkItems, or changes nothing.
StepsAreFillWithSampleWorkItems == [][FillWithSampleWorkItems \/ ActionBetweenSteps]_vars
================================================================================
