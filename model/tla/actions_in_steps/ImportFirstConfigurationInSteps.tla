-------------------- MODULE ImportFirstConfigurationInSteps --------------------
(* Importing the first configuration in two steps, the way a program does it   *)
(* at its start: it looks whether one was ever saved, reads its file, and      *)
(* later saves. Between the two, another program can have imported its own     *)
(* file, and the owner can have replaced that.                                 *)
EXTENDS BackEnd

CONSTANT GuardIsOn          \* TRUE: the save itself refuses when a configuration was saved.

VARIABLE stage              \* How far each caller has got: "start", "looked", "saved" or "refused".

\* Two programs that start on one empty database, each with its own file.
Callers == {"A", "B"}

\* The state the model starts in, and no caller has done anything.
InitInSteps ==
    /\ Init
    /\ stage = [caller \in Callers |-> "start"]

\* No configuration was ever saved.
\* @guard
\* @covered_by OnlyOneCopyRuns A program looks and saves once, at its start, before it serves the owner. Only another program can save a configuration between the two.
NoConfigurationWasSaved == floorConfiguration = None

\* Step 1: a caller looks, and sees that no configuration was ever saved.
Look(caller) ==
    /\ stage[caller] = "start"
    /\ NoConfigurationWasSaved
    /\ stage' = [stage EXCEPT ![caller] = "looked"]
    /\ UNCHANGED vars

\* Step 2: the caller that looked saves the configuration of its file, which passes every check.
Save(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn => NoConfigurationWasSaved              \* the guard, on the save itself
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ stage' = [stage EXCEPT ![caller] = "saved"]
    /\ UNCHANGED <<syncedWorkItems, features, lastReadingsOfGitlab, syncRuns>>

\* Step 2, the other outcome: the guard is on and a configuration was saved, so the import is refused.
Refuse(caller) ==
    /\ stage[caller] = "looked"
    /\ GuardIsOn
    /\ ~NoConfigurationWasSaved
    /\ stage' = [stage EXCEPT ![caller] = "refused"]
    /\ UNCHANGED vars

\* What the rest of the back end can do before, between and after the steps of the callers.
ActionBetweenSteps ==
    /\ SaveConfiguration
    /\ UNCHANGED stage

NextInSteps ==
    \/ \E caller \in Callers : Look(caller) \/ Save(caller) \/ Refuse(caller)
    \/ ActionBetweenSteps

SpecInSteps == InitInSteps /\ [][NextInSteps]_<<vars, stage>>

\* Seen through the variables of the model, a step of a caller is the whole action ImportFirstConfiguration, or changes nothing.
StepsAreImportFirstConfiguration == [][ImportFirstConfiguration \/ ActionBetweenSteps]_vars
================================================================================
