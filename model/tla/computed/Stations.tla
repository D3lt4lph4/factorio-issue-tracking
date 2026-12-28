------------------------------- MODULE Stations --------------------------------
(* The stations; a step is told by the key of its line and its place in it.    *)
EXTENDS PlaceOfWorkItem

\* The step after a given one, on the same line or at the start of the line it feeds, or none.
\* @code backend/crates/domain/src/computed/stations/next_step.rs::next_step
NextStep(stepAddress) ==
    LET line == LineWithKey(stepAddress.lineKey)
    IN  IF stepAddress.step < Len(line.steps)
            THEN [lineKey |-> line.key, step |-> stepAddress.step + 1]
        ELSE IF line.feeds # None /\ LineWithKey(line.feeds).steps # <<>>
            THEN [lineKey |-> line.feeds, step |-> 1]
        ELSE None

\* The open work items at a step, in work or waiting.
\* @code backend/crates/domain/src/computed/stations/work_item_at_step.rs::work_items_at_step
WorkItemsAtStep(stepAddress) ==
    {workItem \in OpenWorkItems :
        LET position == PositionOfWorkItem(workItem)
        IN  /\ position.kind = "at_step"
            /\ position.lineKey = stepAddress.lineKey
            /\ position.step = stepAddress.step}

\* At each station, the work items that entered first are in work, as many as it has places, and the others wait.
\* @code backend/crates/domain/src/computed/stations/work_item_place.rs::work_items_with_place
WorkItemsInWorkOrWaiting(stepAddress) ==
    LET workItems == WorkItemsAtStep(stepAddress)
        placeCount == LineWithKey(stepAddress.lineKey).steps[stepAddress.step].placeCount
        enteredAt(workItem) == PositionOfWorkItem(workItem).enteredAt
        enteredBefore(workItem) == {otherWorkItem \in workItems :
            \/ enteredAt(otherWorkItem) < enteredAt(workItem)
            \/ enteredAt(otherWorkItem) = enteredAt(workItem) /\ otherWorkItem.id < workItem.id}
        inWork == {workItem \in workItems : Cardinality(enteredBefore(workItem)) < placeCount}
    IN  [inWork |-> inWork, waiting |-> workItems \ inWork]

\* Work items wait at a station, and at least as many as it has places.
\* @code backend/crates/domain/src/computed/stations/station_load.rs::is_bottleneck
IsBottleneck(stepAddress) ==
    LET waitingCount == Cardinality(WorkItemsInWorkOrWaiting(stepAddress).waiting)
    IN  /\ waitingCount > 0
        /\ waitingCount >= LineWithKey(stepAddress.lineKey).steps[stepAddress.step].placeCount

\* Whether a station is running, a bottleneck, blocked, starved or idle.
\* @code backend/crates/domain/src/computed/stations/station_state.rs::station_state
StateOfStation(stepAddress) ==
    LET isEmpty == WorkItemsAtStep(stepAddress) = {}
        nextStep == NextStep(stepAddress)
        isStoredBeforeIt(workItem) ==
            LET position == PositionOfWorkItem(workItem)
            IN  position.kind = "in_storage" /\ position.lineKey = stepAddress.lineKey
        someAreStoredBeforeIt == stepAddress.step = 1 /\ \E workItem \in OpenWorkItems : isStoredBeforeIt(workItem)
    IN  IF IsBottleneck(stepAddress) THEN "bottleneck"
        ELSE IF ~isEmpty /\ nextStep # None /\ IsBottleneck(nextStep) THEN "blocked"
        ELSE IF isEmpty /\ someAreStoredBeforeIt THEN "idle"
        ELSE IF isEmpty THEN "starved"
        ELSE "running"
================================================================================
