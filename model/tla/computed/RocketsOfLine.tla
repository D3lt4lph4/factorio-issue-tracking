----------------------------- MODULE RocketsOfLine -----------------------------
(* The work items closed on a line, as the load of rockets or trains.          *)
EXTENDS PlaceOfWorkItem, WorkingTime

\* For each iteration, the work items closed on a line, as the load of a rocket or a train. They are those closed during its dates; the rocket loading is that of the latest iteration that has started and is not over, those launched are of the iterations over.
\* @code backend/crates/flow/src/line_floor/silo.rs::silo
RocketsOfLine(line, now) ==
    LET today == now \div MinutesPerDay
        closedOnLine == {workItem \in syncedFloor.workItems :
            ~IsOpen(workItem) /\ LineAClosedWorkItemWasOn(workItem) = line.key}
        iterations == {workItem.iteration : workItem \in syncedFloor.workItems} \ {None}
        startedIterations == {iteration \in iterations :
            /\ iteration.startDate # None
            /\ iteration.dueDate # None
            /\ iteration.startDate <= today}
        rocket(iteration) ==
            [iteration |-> iteration,
             workItemIds |-> {workItem.id : workItem \in {closedWorkItem \in closedOnLine :
                /\ closedWorkItem.closedAt # None
                /\ closedWorkItem.closedAt \div MinutesPerDay \in iteration.startDate..iteration.dueDate}}]
        iterationsNotOver == {iteration \in startedIterations : iteration.dueDate >= today}
        latest(someIterations) == CHOOSE iteration \in someIterations : \A otherIteration \in someIterations :
            \/ otherIteration.startDate < iteration.startDate
            \/ /\ otherIteration.startDate = iteration.startDate
               /\ otherIteration.dueDate <= iteration.dueDate
    IN  [loadingRocket |-> IF iterationsNotOver = {} THEN None ELSE rocket(latest(iterationsNotOver)),
         launchedRockets |-> {rocket(iteration) : iteration \in startedIterations \ iterationsNotOver},
         closedWorkItemCount |-> Cardinality(closedOnLine)]
================================================================================
