---------------------------- MODULE PlaceOfWorkItem ----------------------------
(* Where a work item is.                                                       *)
EXTENDS SyncedFloor, LineOfWorkItem, TLC

\* The path of a group or project contains the other path, on whole names; a path does not contain itself.
\* @code backend/crates/domain/src/computed/place_of_work_item/path_below.rs::path_below
PathContains(containingPath, path) ==
    /\ Len(containingPath) < Len(path)
    /\ SubSeq(path, 1, Len(containingPath)) = containingPath

\* The first client whose label the work item carries, else the first whose projects contain its project, else none.
\* @code backend/crates/domain/src/computed/place_of_work_item/client_of.rs::client_of
ClientOf(workItem) ==
    LET clients == floorConfiguration.clients
        labelled == {position \in DOMAIN clients : clients[position].label \in workItem.labels}
        inProject == {position \in DOMAIN clients : \E clientPath \in clients[position].projects :
            clientPath = workItem.projectPath \/ PathContains(clientPath, workItem.projectPath)}
        first(positions) == CHOOSE position \in positions : \A otherPosition \in positions : position <= otherPosition
    IN  CASE labelled # {} -> clients[first(labelled)].key
          [] labelled = {} /\ inProject # {} -> clients[first(inProject)].key
          [] OTHER -> None

\* A work item together with the client it belongs to, as the rules that give it its line look at it.
\* @code backend/crates/domain/src/computed/place_of_work_item/work_item_with_history.rs::WorkItemWithHistory
WorkItemWithClient(workItem) == workItem @@ [client |-> ClientOf(workItem)]

\* The line that has this key.
\* @checking
LineWithKey(lineKey) == CHOOSE line \in Members(floorConfiguration.lines) : line.key = lineKey

\* When a work item came where a label places it: the last time the label was added, else its creation.
\* @code backend/crates/domain/src/computed/place_of_work_item/label_added_at.rs::label_added_at
LabelAddedAt(workItem, label) ==
    LET additions == {labelChange \in LabelChanges :
            labelChange.workItemId = workItem.id /\ labelChange.action = "added" /\ labelChange.label = label}
        moments == {labelChange.changedAt : labelChange \in additions}
    IN  IF moments = {}
        THEN workItem.createdAt
        ELSE CHOOSE moment \in moments : \A otherMoment \in moments : otherMoment <= moment

\* The exit, parked tank, step or storage of its line where a work item is, or that it is spilled beside that line, or that no line holds it. An exit wins over a parked tank, which wins over a step, which wins over the storage; of several steps, the one entered last wins.
\* @code backend/crates/domain/src/computed/place_of_work_item/work_item_position.rs::work_item_position
PositionOfWorkItem(workItem) ==
    LET holding == LineHoldingWorkItem(floorConfiguration, WorkItemWithClient(workItem))
        line == LineWithKey(holding.lineKey)
        carried(parts) == {position \in DOMAIN parts : parts[position].label \in workItem.labels}
        first(positions) == CHOOSE position \in positions : \A otherPosition \in positions : position <= otherPosition
        enteredAt(stepPosition) == LabelAddedAt(workItem, line.steps[stepPosition].label)
        enteredLast(stepPositions) == CHOOSE position \in stepPositions : \A otherPosition \in stepPositions :
            \/ enteredAt(otherPosition) < enteredAt(position)
            \/ enteredAt(otherPosition) = enteredAt(position) /\ otherPosition <= position
    IN  IF holding.outcome = "err"
            THEN [kind |-> "on_no_line", noLineReason |-> holding.noLineReason]
        ELSE IF carried(line.exits) # {}
            THEN [kind |-> "in_exit", lineKey |-> line.key, exit |-> first(carried(line.exits))]
        ELSE IF carried(line.parkedTanks) # {}
            THEN [kind |-> "parked", lineKey |-> line.key, parkedTank |-> first(carried(line.parkedTanks))]
        ELSE IF carried(line.steps) # {}
            THEN [kind |-> "at_step", lineKey |-> line.key, step |-> enteredLast(carried(line.steps)),
                  enteredAt |-> enteredAt(enteredLast(carried(line.steps)))]
        ELSE IF line.storage # None /\ line.storage.label \in workItem.labels
            THEN [kind |-> "in_storage", lineKey |-> line.key,
                  enteredAt |-> LabelAddedAt(workItem, line.storage.label)]
        ELSE [kind |-> "spilled", lineKey |-> line.key]

\* The work items that are not closed.
\* @code backend/crates/domain/src/computed/place_of_work_item/positioned_work_item.rs::open_work_item_position
OpenWorkItems == {workItem \in WorkItems : IsOpen(workItem)}

\* The line a work item was on when it was closed, told by its labels or, when they were removed, by its label changes. The label changes are looked at when it carries no main label any more: the one it received last counts. It is none when the work item never was at a step of that line, or left it through an exit.
\* @code backend/crates/domain/src/computed/place_of_work_item/line_that_held_closed_work_item.rs::line_that_held_closed_work_item
LineAClosedWorkItemWasOn(workItem) ==
    LET lines == Members(floorConfiguration.lines)
        additions == {labelChange \in LabelChanges :
            labelChange.workItemId = workItem.id /\ labelChange.action = "added"}
        additionsOfMainLabels == {addition \in additions : \E line \in lines : line.mainLabel = addition.label}
        lastAddition == CHOOSE addition \in additionsOfMainLabels :
            \A otherAddition \in additionsOfMainLabels : otherAddition.changedAt <= addition.changedAt
        carriesNoMainLabel(holding) ==
            holding.outcome = "err" /\ holding.noLineReason.kind = "no_main_label"
        holdingByItsLabels == LineHoldingWorkItem(floorConfiguration, WorkItemWithClient(workItem))
        lastHolding ==
            IF carriesNoMainLabel(holdingByItsLabels) /\ additionsOfMainLabels # {}
            THEN LineOfMainLabelTaking(floorConfiguration, lastAddition.label, WorkItemWithClient(workItem))
            ELSE holdingByItsLabels
        lastLine == LineWithKey(lastHolding.lineKey)
        leftThroughAnExit == \E exit \in Members(lastLine.exits) : exit.label \in workItem.labels
        wasAtAStep == \E step \in Members(lastLine.steps) :
            step.label \in workItem.labels \/ \E addition \in additions : addition.label = step.label
    IN  IF lastHolding.outcome = "ok" /\ ~leftThroughAnExit /\ wasAtAStep THEN lastLine.key ELSE None

\* The line whose end a closed work item left by, or none when it was not released.
\* @code backend/crates/domain/src/computed/place_of_work_item/released.rs::released_from_line
LineThatReleasedWorkItem(workItem) ==
    LET lineKey == LineAClosedWorkItemWasOn(workItem)
    IN  IF ~IsOpen(workItem) /\ lineKey # None /\ LineWithKey(lineKey).feeds = None THEN lineKey ELSE None
================================================================================
