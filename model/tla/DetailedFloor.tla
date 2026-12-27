----------------------------- MODULE DetailedFloor -----------------------------
(* The checked part of the back end: how a work item gets its line. The whole  *)
(* back end is in BackEnd.tla; both take the rules from LineOfWorkItem.tla.    *)
(* Here a line is only its key, its main label and its restriction, and the    *)
(* client of a work item is given. The line of a work item is not kept, it is  *)
(* computed, and the computed floor is checked to behave like SimpleFloor.tla. *)
EXTENDS LineOfWorkItem

CONSTANTS
    WorkItemIds,            \* The work items GitLab can deliver, by their id.
    MainLabels,             \* The labels a line can have as main label.
    EmailRestrictions,      \* What a line can ask of e-mail origin: {"true", "false"}, or {} to leave origin out.
    MaximumLineCount,       \* A written configuration has at most this many lines.
    LinesCompared           \* EveryPair, as the code does, or NeighboursOnly, the fault it once had.

VARIABLES
    \* The lines of the configuration in force, in file order, and the priority of the main labels.
    \* @code backend/crates/domain/src/floor_configuration.rs::FloorConfiguration
    floorConfiguration,
    \* For each work item synced so far, what was last read of it.
    \* @code backend/crates/domain/src/synced_floor.rs::SyncedFloor
    workItems

vars == <<floorConfiguration, workItems>>

ASSUME LinesCompared \in {EveryPair, NeighboursOnly}

ASSUME EmailRestrictions \in {{}, {"true", "false"}}

--------------------------------------------------------------------------------
(* The configurations and work items the checker tries *)

\* The restrictions a line is given.
\* @checking
WrittenRestrictions == {only \in LineOnly : only.byEmail \in EmailRestrictions \cup {None}}

\* The key of a line, told by its position in the file.
\* @checking
LineKeyAt(lineIndex) == <<"line1", "line2", "line3", "line4">>[lineIndex]

ASSUME MaximumLineCount \in 1..4

\* Every key a line can have.
\* @checking
LineKeys == {LineKeyAt(lineIndex) : lineIndex \in 1..MaximumLineCount}

\* Every list of lines the owner can write; a configuration without lines is refused by the code.
\* @checking
WrittenLines ==
    UNION {
        {[lineIndex \in 1..lineCount |->
            [key |-> LineKeyAt(lineIndex),
             mainLabel |-> lineChoices[lineIndex].mainLabel,
             only |-> lineChoices[lineIndex].only]] :
                lineChoices \in [1..lineCount -> [mainLabel : MainLabels, only : WrittenRestrictions]]} :
        lineCount \in 1..MaximumLineCount}

\* Every priority list the owner can write, a label twice or a label of no line included.
\* @checking
WrittenMainLabelPriorities ==
    UNION {[1..labelCount -> MainLabels] : labelCount \in 0..Cardinality(MainLabels)}

\* Every work item a sync can read, with only what decides its line.
\* @checking
PossibleWorkItems ==
    [labels : SUBSET MainLabels,
     client : ClientKeys \cup {None},
     createdByEmail : {"false"} \cup EmailRestrictions,
     state : WorkItemStates]

\* The written configurations that pass the checks that matter for the line of a work item.
\* @checking
ValidFloorConfigurations(linesCompared) ==
    {configuration \in [lines : WrittenLines, mainLabelPriority : WrittenMainLabelPriorities] :
        /\ ValidateMainLabels(configuration.lines, linesCompared)
        /\ ValidateMainLabelPriority(configuration.mainLabelPriority, configuration.lines)}

\* The configurations the save lets through. It has no parameter so that TLC computes it once.
\* @checking
SavableFloorConfigurations == ValidFloorConfigurations(LinesCompared)

--------------------------------------------------------------------------------
(* The ways the state changes *)

\* The floor starts on any configuration that is truly sound, before the first sync.
Init ==
    /\ floorConfiguration \in ValidFloorConfigurations(EveryPair)
    /\ workItems = [workItemId \in {} |-> None]

\* What the store keeps of one work item is replaced by what the sync read; the others stay as they are.
\* @code backend/crates/store/src/synced_work_item.rs::save
SaveWorkItem(workItemId, workItem) ==
    /\ workItems' = [knownId \in DOMAIN workItems \cup {workItemId} |->
            IF knownId = workItemId THEN workItem ELSE workItems[knownId]]
    /\ UNCHANGED floorConfiguration

\* A sync reads a work item for the first time; it can already be closed.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
WorkItemArrives(workItemId) ==
    /\ workItemId \notin DOMAIN workItems
    /\ \E workItem \in PossibleWorkItems : SaveWorkItem(workItemId, workItem)

\* A sync reads new labels, or another client or origin, on a work item that stays open or stays closed.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
WorkItemChanges(workItemId) ==
    /\ workItemId \in DOMAIN workItems
    /\ \E workItem \in PossibleWorkItems :
        /\ workItem.state = workItems[workItemId].state
        /\ SaveWorkItem(workItemId, workItem)

\* A sync reads that a work item was closed, its labels perhaps changed too.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
WorkItemCloses(workItemId) ==
    /\ workItemId \in DOMAIN workItems
    /\ workItems[workItemId].state = "opened"
    /\ \E workItem \in PossibleWorkItems : workItem.state = "closed" /\ SaveWorkItem(workItemId, workItem)

\* A sync reads that a closed work item was opened again, its labels perhaps changed too.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
WorkItemReopens(workItemId) ==
    /\ workItemId \in DOMAIN workItems
    /\ workItems[workItemId].state = "closed"
    /\ \E workItem \in PossibleWorkItems : workItem.state = "opened" /\ SaveWorkItem(workItemId, workItem)

\* The owner saves any configuration that passes the checks, whatever was in force; no work item changes.
\* @code backend/crates/api/src/route/save_floor_configuration.rs::save_floor_configuration
SaveFloorConfiguration ==
    /\ floorConfiguration' \in SavableFloorConfigurations
    /\ UNCHANGED workItems

\* The only ways the state changes; a sync saves work items one by one.
Next ==
    \/ \E workItemId \in WorkItemIds :
        \/ WorkItemArrives(workItemId)
        \/ WorkItemChanges(workItemId)
        \/ WorkItemCloses(workItemId)
        \/ WorkItemReopens(workItemId)
    \/ SaveFloorConfiguration

Spec == Init /\ [][Next]_vars

\* The same floor when nothing happens but work items arriving. As it starts on any sound configuration and a work item
\* arrives with any values, it reaches every state that `Spec` reaches with EveryPair, in far fewer steps: it serves to
\* check the invariants on more configurations.
SpecOfArrivals == Init /\ [][\E workItemId \in WorkItemIds : WorkItemArrives(workItemId)]_vars

--------------------------------------------------------------------------------
(* What must always be true *)

\* A work item is held by at most one line.
\* @test backend/crates/flow/tests/invariants/at_most_one_line.rs::a_work_item_is_held_by_at_most_one_line
AtMostOneLine ==
    \A workItemId \in DOMAIN workItems : IsTakenByAtMostOneLine(floorConfiguration, workItems[workItemId])

\* The place that is not a line, as in SimpleFloor.tla.
\* @checking
Ore == "ore"

\* Every open work item is in exactly one place: the only line that could take it, or the ore when none could.
\* @test backend/crates/flow/tests/invariants/exactly_one_place.rs::an_open_work_item_is_in_exactly_one_place
ExactlyOnePlace ==
    \A workItemId \in {knownId \in DOMAIN workItems : IsOpen(workItems[knownId])} :
        LET workItem == workItems[workItemId]
            lineKeysTakingIt == {line.key : line \in LinesTakingWorkItem(floorConfiguration, workItem)}
        IN  Cardinality(lineKeysTakingIt \cup (IF IsOre(floorConfiguration, workItem) THEN {Ore} ELSE {})) = 1

\* The line shown to hold a work item is one that takes it by its main label and restriction.
\* @test backend/crates/flow/tests/invariants/held_by_the_line_that_takes_it.rs::a_work_item_is_held_by_the_line_that_takes_it
HoldingLineTakesWorkItem ==
    \A workItemId \in DOMAIN workItems : IsHeldByLineTakingIt(floorConfiguration, workItems[workItemId])

--------------------------------------------------------------------------------
(* The mapping to SimpleFloor.tla *)

\* The known work items that are open: those a person sees on the floor.
OpenWorkItems == {workItemId \in DOMAIN workItems : IsOpen(workItems[workItemId])}

\* The answer of `LineHoldingWorkItem` for every configuration and work item, as a table: it says nothing new. TLCEval
\* makes TLC compute each answer once instead of at every step it compares. It is read lines first, then priority, then
\* work item, because TLC searches each level from its start.
\* @checking
HoldingTable ==
    TLCEval([lines \in {configuration.lines : configuration \in SavableFloorConfigurations} |->
        TLCEval([mainLabelPriority \in WrittenMainLabelPriorities |->
            TLCEval([workItem \in PossibleWorkItems |->
                LineHoldingWorkItem([lines |-> lines, mainLabelPriority |-> mainLabelPriority], workItem)])])])

\* The place of a work item in the simple floor: the line that holds it, or the ore.
\* @checking
PlaceOf(workItemId) ==
    LET holding == HoldingTable[floorConfiguration.lines][floorConfiguration.mainLabelPriority][workItems[workItemId]]
    IN  IF holding.outcome = "ok" THEN holding.lineKey ELSE Ore

\* The simple floor, read out of what the code keeps: a line holds the open work items for which the code answers it.
\* @checking
Simple == INSTANCE SimpleFloor WITH
    workItemsOnFloor <- OpenWorkItems,
    workItemsOfLine <-
        [lineKey \in {line.key : line \in Members(floorConfiguration.lines)} |->
            {workItemId \in OpenWorkItems : PlaceOf(workItemId) = lineKey}],
    ore <- {workItemId \in OpenWorkItems : PlaceOf(workItemId) = Ore}

\* Everything the detailed floor does is something the simple floor allows, or changes nothing a person sees.
ImplementsSimpleFloor == Simple!Spec
================================================================================
