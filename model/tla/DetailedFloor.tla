----------------------------- MODULE DetailedFloor -----------------------------
(* The floor as the code keeps it: a floor configuration and the work items    *)
(* last synced. The line of a work item is not kept, it is computed from both. *)
(* This module checks that the computed floor behaves like SimpleFloor.tla.    *)
(* Rust paths are given from backend/crates/.                                  *)
EXTENDS Naturals, Sequences, FiniteSets, TLC

CONSTANTS
    WorkItemIds,            \* The work items GitLab can deliver, by their id.
    MainLabels,             \* The labels a line can have as main label.
    ClientKeys,             \* The clients of the configuration, by their key.
    EmailRestrictions,      \* What a line can ask of e-mail origin: {"true", "false"}, or {} to leave origin out.
    MaximumLineCount,       \* A written configuration has at most this many lines.
    LinesCompared           \* EveryPair, as the code does, or NeighboursOnly, the fault it once had.

VARIABLES
    floorConfiguration,     \* The configuration in force: its lines in file order, and the priority of the main labels.
    workItems               \* For each work item synced so far, what was last read of it.

vars == <<floorConfiguration, workItems>>

EveryPair == "every pair"
NeighboursOnly == "neighbours only"

ASSUME LinesCompared \in {EveryPair, NeighboursOnly}

\* Stands for an absent value, Rust's `None`.
None == "none"

ASSUME None \notin ClientKeys

ASSUME EmailRestrictions \in {{}, {"true", "false"}}

--------------------------------------------------------------------------------
(* What is kept *)

\* The restriction of a line: the client and the origin of the work items it takes, None for any.
\* Mirrors `LineOnly` in domain/src/line.rs.
LineOnly == [client : ClientKeys \cup {None}, byEmail : EmailRestrictions \cup {None}]

\* A line that restricts neither client nor origin has no `only`. The code refuses an `only` that restricts nothing
\* (config/src/validate_line.rs), so no other line looks like this.
Unrestricted == [client |-> None, byEmail |-> None]

\* The key of a line, told by its position in the file.
LineKeyAt(lineIndex) == <<"line1", "line2", "line3", "line4">>[lineIndex]

ASSUME MaximumLineCount \in 1..4

\* Every key a line can have.
LineKeys == {LineKeyAt(lineIndex) : lineIndex \in 1..MaximumLineCount}

\* Every list of lines the owner can write; a configuration without lines is refused by the code.
\* Mirrors `Line` in domain/src/line.rs, of which only what decides the line of a work item is kept.
WrittenLines ==
    UNION {
        {[lineIndex \in 1..lineCount |->
            [key |-> LineKeyAt(lineIndex),
             mainLabel |-> lineChoices[lineIndex].mainLabel,
             only |-> lineChoices[lineIndex].only]] :
                lineChoices \in [1..lineCount -> [mainLabel : MainLabels, only : LineOnly]]} :
        lineCount \in 1..MaximumLineCount}

\* Every priority list the owner can write, a label twice or a label of no line included.
WrittenMainLabelPriorities ==
    UNION {[1..labelCount -> MainLabels] : labelCount \in 0..Cardinality(MainLabels)}

\* A work item as last synced. `client` is the answer of `client_of` (flow/src/client_of.rs), which the code computes
\* from the labels and the project; here it is given. Mirrors `WorkItem` in domain/src/work_item.rs.
WorkItem ==
    [labels : SUBSET MainLabels,
     client : ClientKeys \cup {None},
     createdByEmail : {"false"} \cup EmailRestrictions,
     state : {"opened", "closed"}]

--------------------------------------------------------------------------------
(* The precondition of saving a configuration *)

\* Some work item can be taken by both restrictions: they do not name two clients, and do not take opposite origins.
\* Mirrors `can_take_the_same_work_item` in config/src/validate_main_labels.rs.
CanTakeTheSameWorkItem(only, otherOnly) ==
    LET clientsDiffer ==
            only.client # None /\ otherOnly.client # None /\ only.client # otherOnly.client
        oneTakesEmailsAndTheOtherDoesNot ==
            only.byEmail # None /\ otherOnly.byEmail # None /\ only.byEmail # otherOnly.byEmail
    IN  ~clientsDiffer /\ ~oneTakesEmailsAndTheOtherDoesNot

\* A work item could be on either of the two lines, so they may not stand together.
\* Mirrors `clash_of_lines` in config/src/validate_main_labels.rs.
ClashOfLines(line, otherLine) ==
    /\ line.mainLabel = otherLine.mainLabel
    /\ \/ line.only = Unrestricted /\ otherLine.only = Unrestricted
       \/ /\ line.only # Unrestricted
          /\ otherLine.only # Unrestricted
          /\ CanTakeTheSameWorkItem(line.only, otherLine.only)

\* No two of the lines compared clash. The code compares every pair; NeighboursOnly is the fault kept as a demonstration.
\* Mirrors `validate_main_labels` in config/src/validate_main_labels.rs.
ValidateMainLabels(lines, linesCompared) ==
    \A laterIndex \in DOMAIN lines : \A earlierIndex \in 1..(laterIndex - 1) :
        (linesCompared = EveryPair \/ earlierIndex = laterIndex - 1)
            => ~ClashOfLines(lines[earlierIndex], lines[laterIndex])

\* The priority lists main labels of lines, each once; it may leave some out.
\* Mirrors `validate_main_label_priority` in config/src/validate_main_label_priority.rs.
ValidateMainLabelPriority(mainLabelPriority, lines) ==
    \A position \in DOMAIN mainLabelPriority :
        /\ \A earlierPosition \in 1..(position - 1) :
            mainLabelPriority[earlierPosition] # mainLabelPriority[position]
        /\ \E lineIndex \in DOMAIN lines : lines[lineIndex].mainLabel = mainLabelPriority[position]

\* The written configurations that pass the checks that matter for the line of a work item.
\* Mirrors `validate_floor_configuration` in config/src/validate_floor_configuration.rs.
ValidFloorConfigurations(linesCompared) ==
    {configuration \in [lines : WrittenLines, mainLabelPriority : WrittenMainLabelPriorities] :
        /\ ValidateMainLabels(configuration.lines, linesCompared)
        /\ ValidateMainLabelPriority(configuration.mainLabelPriority, configuration.lines)}

\* The configurations the save lets through. It has no parameter so that TLC computes it once.
SavableFloorConfigurations == ValidFloorConfigurations(LinesCompared)

--------------------------------------------------------------------------------
(* What is computed from the state *)

\* The main labels of the lines that the work item carries, each once, in the order of the lines.
\* Mirrors `carried_main_labels` in flow/src/chosen_main_label.rs.
CarriedMainLabels(lines, workItem) ==
    LET isFirstOfItsMainLabel(line) ==
            \E lineIndex \in DOMAIN lines :
                /\ lines[lineIndex] = line
                /\ \A earlierIndex \in 1..(lineIndex - 1) : lines[earlierIndex].mainLabel # line.mainLabel
        isCarried(line) == line.mainLabel \in workItem.labels /\ isFirstOfItsMainLabel(line)
        carriedLines == SelectSeq(lines, isCarried)
    IN  [position \in 1..Len(carriedLines) |-> carriedLines[position].mainLabel]

\* The set of the values of a list.
Members(list) == {list[position] : position \in DOMAIN list}

\* The first position of the list whose value is one of these; asked only when there is one.
FirstPositionOf(list, values) ==
    CHOOSE position \in DOMAIN list :
        /\ list[position] \in values
        /\ \A earlierPosition \in 1..(position - 1) : list[earlierPosition] \notin values

\* The one main label that decides the line of a work item, or the reason why there is none. A single one is chosen even
\* if the priority does not list it; of several, the first listed, and none as soon as one of them is not listed.
\* Mirrors `chosen_main_label` in flow/src/chosen_main_label.rs; `outcome` tells Rust's `Ok` from `Err`.
ChosenMainLabel(configuration, workItem) ==
    LET carriedMainLabels == CarriedMainLabels(configuration.lines, workItem)
        priority == configuration.mainLabelPriority
    IN  CASE Len(carriedMainLabels) = 0 ->
                [outcome |-> "err", noLineReason |-> [kind |-> "no_main_label"]]
          [] Len(carriedMainLabels) = 1 ->
                [outcome |-> "ok", mainLabel |-> carriedMainLabels[1]]
          [] OTHER ->
                IF Members(carriedMainLabels) \subseteq Members(priority)
                THEN [outcome |-> "ok",
                      mainLabel |-> priority[FirstPositionOf(priority, Members(carriedMainLabels))]]
                ELSE [outcome |-> "err",
                      noLineReason |-> [kind |-> "main_labels_without_priority",
                                        mainLabels |-> carriedMainLabels]]

\* The restriction lets the work item in: its client and its origin are those asked for, where one is asked for.
\* Mirrors `restriction_takes` in flow/src/line_holding_work_item.rs.
RestrictionTakes(only, workItem) ==
    /\ only.client # None => workItem.client = only.client
    /\ only.byEmail # None => workItem.createdByEmail = only.byEmail

\* The line that holds a work item, or the reason why none does: among the lines of the chosen main label, the first
\* restricted one that takes it, or else the first unrestricted one. Whether the work item is open is not looked at.
\* Mirrors `line_holding_work_item` and `line_of_main_label_taking` in flow/src/line_holding_work_item.rs.
LineHoldingWorkItem(configuration, workItem) ==
    LET lines == configuration.lines
        chosen == ChosenMainLabel(configuration, workItem)
        restrictedLinesTakingIt == {lineIndex \in DOMAIN lines :
            /\ lines[lineIndex].mainLabel = chosen.mainLabel
            /\ lines[lineIndex].only # Unrestricted
            /\ RestrictionTakes(lines[lineIndex].only, workItem)}
        unrestrictedLines == {lineIndex \in DOMAIN lines :
            /\ lines[lineIndex].mainLabel = chosen.mainLabel
            /\ lines[lineIndex].only = Unrestricted}
        first(lineIndexes) == CHOOSE lineIndex \in lineIndexes :
            \A otherIndex \in lineIndexes : lineIndex <= otherIndex
    IN  CASE chosen.outcome = "err" -> chosen
          [] chosen.outcome = "ok" /\ restrictedLinesTakingIt # {} ->
                [outcome |-> "ok", lineKey |-> lines[first(restrictedLinesTakingIt)].key]
          [] chosen.outcome = "ok" /\ restrictedLinesTakingIt = {} /\ unrestrictedLines # {} ->
                [outcome |-> "ok", lineKey |-> lines[first(unrestrictedLines)].key]
          [] OTHER ->
                [outcome |-> "err",
                 noLineReason |-> [kind |-> "not_taken_by_lines_of_main_label",
                                   mainLabel |-> chosen.mainLabel]]

\* Why no line holds a work item; asked only of a work item that no line holds.
\* Mirrors `NoLineReason` in flow/src/no_line_reason.rs, with the kinds as they are served.
NoLineReason(configuration, workItem) == LineHoldingWorkItem(configuration, workItem).noLineReason

\* Any work item that is not closed is open. Mirrors `is_open` in flow/src/work_item_state.rs.
IsOpen(workItem) == workItem.state # "closed"

--------------------------------------------------------------------------------
(* The ways the state changes *)

\* The floor starts on any configuration that is truly sound, before the first sync.
Init ==
    /\ floorConfiguration \in ValidFloorConfigurations(EveryPair)
    /\ workItems = [workItemId \in {} |-> None]

\* What the store keeps of one work item is replaced by what the sync read; the others stay as they are.
\* Mirrors the save of one work item in store/src/synced_work_item.rs.
SaveWorkItem(workItemId, workItem) ==
    /\ workItems' = [knownId \in DOMAIN workItems \cup {workItemId} |->
            IF knownId = workItemId THEN workItem ELSE workItems[knownId]]
    /\ UNCHANGED floorConfiguration

\* A sync reads a work item for the first time; it can already be closed. Mirrors sync/src/run_sync.rs.
WorkItemArrives(workItemId) ==
    /\ workItemId \notin DOMAIN workItems
    /\ \E workItem \in WorkItem : SaveWorkItem(workItemId, workItem)

\* A sync reads new labels, or another client or origin, on a work item that stays open or stays closed.
\* Mirrors sync/src/run_sync.rs.
WorkItemChanges(workItemId) ==
    /\ workItemId \in DOMAIN workItems
    /\ \E workItem \in WorkItem :
        /\ workItem.state = workItems[workItemId].state
        /\ SaveWorkItem(workItemId, workItem)

\* A sync reads that a work item was closed, its labels perhaps changed too. Mirrors sync/src/run_sync.rs.
WorkItemCloses(workItemId) ==
    /\ workItemId \in DOMAIN workItems
    /\ workItems[workItemId].state = "opened"
    /\ \E workItem \in WorkItem : workItem.state = "closed" /\ SaveWorkItem(workItemId, workItem)

\* A sync reads that a closed work item was opened again, its labels perhaps changed too. Mirrors sync/src/run_sync.rs.
WorkItemReopens(workItemId) ==
    /\ workItemId \in DOMAIN workItems
    /\ workItems[workItemId].state = "closed"
    /\ \E workItem \in WorkItem : workItem.state = "opened" /\ SaveWorkItem(workItemId, workItem)

\* The owner saves any configuration that passes the checks, whatever was in force; no work item changes.
\* Mirrors the save route, which calls config/src/validate_floor_configuration.rs.
SaveFloorConfiguration ==
    /\ floorConfiguration' \in SavableFloorConfigurations
    /\ UNCHANGED workItems

\* A sync reads one work item: it saves them one by one. Mirrors `read_and_save` in sync/src/run_sync.rs.
SyncWorkItem ==
    \E workItemId \in WorkItemIds :
        \/ WorkItemArrives(workItemId)
        \/ WorkItemChanges(workItemId)
        \/ WorkItemCloses(workItemId)
        \/ WorkItemReopens(workItemId)

\* The only ways the state changes.
Next == SyncWorkItem \/ SaveFloorConfiguration

Spec == Init /\ [][Next]_vars

\* The same floor when nothing happens but work items arriving. As it starts on any sound configuration and a work item
\* arrives with any values, it reaches every state that `Spec` reaches with EveryPair, in far fewer steps: it serves to
\* check the invariants on more configurations.
SpecOfArrivals == Init /\ [][\E workItemId \in WorkItemIds : WorkItemArrives(workItemId)]_vars

--------------------------------------------------------------------------------
(* What must always be true *)

\* The lines a work item could be on, told without choosing one: those of its chosen main label whose restriction takes
\* it, and those without a restriction when no restricted one takes it. It mirrors no Rust function on purpose: it is
\* the rule of the product, against which the choice made by `line_holding_work_item` is judged.
LinesTakingWorkItem(configuration, workItem) ==
    LET chosen == ChosenMainLabel(configuration, workItem)
        linesOfMainLabel == IF chosen.outcome = "err" THEN {} ELSE
            {line \in Members(configuration.lines) : line.mainLabel = chosen.mainLabel}
        restrictedLinesTakingIt == {line \in linesOfMainLabel :
            line.only # Unrestricted /\ RestrictionTakes(line.only, workItem)}
    IN  IF restrictedLinesTakingIt # {}
        THEN restrictedLinesTakingIt
        ELSE {line \in linesOfMainLabel : line.only = Unrestricted}

\* No work item could be on two lines, so the order of the lines in the file never decides.
AtMostOneLine ==
    \A workItemId \in DOMAIN workItems :
        Cardinality(LinesTakingWorkItem(floorConfiguration, workItems[workItemId])) <= 1

\* The place that is not a line, as in SimpleFloor.tla.
Ore == "ore"

\* An open work item that no line holds is ore. Mirrors `ore_work_item` in flow/src/ore_patches/ore_work_item.rs.
IsOre(workItem) ==
    IsOpen(workItem) /\ LineHoldingWorkItem(floorConfiguration, workItem).outcome = "err"

\* Every open work item is in exactly one place: the only line that could take it, or the ore when none could.
ExactlyOnePlace ==
    \A workItemId \in {knownId \in DOMAIN workItems : IsOpen(workItems[knownId])} :
        LET workItem == workItems[workItemId]
            lineKeysTakingIt == {line.key : line \in LinesTakingWorkItem(floorConfiguration, workItem)}
        IN  Cardinality(lineKeysTakingIt \cup (IF IsOre(workItem) THEN {Ore} ELSE {})) = 1

\* The line the code picks is one that takes the work item.
HoldingLineTakesWorkItem ==
    \A workItemId \in DOMAIN workItems :
        LET holding == LineHoldingWorkItem(floorConfiguration, workItems[workItemId])
        IN  holding.outcome = "ok" =>
                \E line \in LinesTakingWorkItem(floorConfiguration, workItems[workItemId]) :
                    line.key = holding.lineKey

--------------------------------------------------------------------------------
(* The mapping to SimpleFloor.tla *)

\* The known work items that are open: those a person sees on the floor.
OpenWorkItems == {workItemId \in DOMAIN workItems : IsOpen(workItems[workItemId])}

\* The answer of `LineHoldingWorkItem` for every configuration and work item, as a table: it says nothing new. TLCEval
\* makes TLC compute each answer once instead of at every step it compares. It is read lines first, then priority, then
\* work item, because TLC searches each level from its start.
HoldingTable ==
    TLCEval([lines \in {configuration.lines : configuration \in SavableFloorConfigurations} |->
        TLCEval([mainLabelPriority \in WrittenMainLabelPriorities |->
            TLCEval([workItem \in WorkItem |->
                LineHoldingWorkItem([lines |-> lines, mainLabelPriority |-> mainLabelPriority], workItem)])])])

\* The place of a work item in the simple floor: the line that holds it, or the ore.
PlaceOf(workItemId) ==
    LET holding == HoldingTable[floorConfiguration.lines][floorConfiguration.mainLabelPriority][workItems[workItemId]]
    IN  IF holding.outcome = "ok" THEN holding.lineKey ELSE Ore

\* The simple floor, read out of what the code keeps: a line holds the open work items for which the code answers it.
Simple == INSTANCE SimpleFloor WITH
    workItemsOnFloor <- OpenWorkItems,
    workItemsOfLine <-
        [lineKey \in {line.key : line \in Members(floorConfiguration.lines)} |->
            {workItemId \in OpenWorkItems : PlaceOf(workItemId) = lineKey}],
    ore <- {workItemId \in OpenWorkItems : PlaceOf(workItemId) = Ore}

\* Everything the detailed floor does is something the simple floor allows, or changes nothing a person sees.
ImplementsSimpleFloor == Simple!Spec
================================================================================
