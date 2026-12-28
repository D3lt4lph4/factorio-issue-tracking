------------------------------ MODULE ServedFloor ------------------------------
(* The floor that is served: everything the page needs to draw it.             *)
EXTENDS ChecksOfConfiguration, Stations, DeadlineOfWorkItem, WarningsOfWorkItem, StoredWorkItems, RocketsOfLine, ProgressOfFeatures, OrePatches

\* One line as the page draws it: its stations with their work items, and what stands beside them.
\* @code backend/crates/domain/src/computed/served_floor/line_floor.rs::line_floors
LineFloor(line, now) ==
    LET floorWorkItem(workItem) ==
            [workItemId |-> workItem.id,
             age |-> AgeOfWorkItem(workItem, now),
             deadlineStatus |-> DeadlineStatusOfWorkItem(workItem, now),
             warnings |-> WarningsOfWorkItem(workItem)]
        stationFloor(stepAddress) ==
            LET placed == WorkItemsInWorkOrWaiting(stepAddress)
            IN  [state |-> StateOfStation(stepAddress),
                 inWork |-> {floorWorkItem(workItem) : workItem \in placed.inWork},
                 waiting |-> {floorWorkItem(workItem) : workItem \in placed.waiting}]
        idsAt(workItems, position) ==
            {workItem.id : workItem \in {anyWorkItem \in workItems : PositionOfWorkItem(anyWorkItem) = position}}
    IN  [key |-> line.key,
         stationFloors |-> [step \in DOMAIN line.steps |-> stationFloor([lineKey |-> line.key, step |-> step])],
         exitCounts |-> [exit \in DOMAIN line.exits |-> Cardinality(
            idsAt(WorkItems, [kind |-> "in_exit", lineKey |-> line.key, exit |-> exit]))],
         releasedWorkItemCount |->
            Cardinality({workItem \in WorkItems : LineThatReleasedWorkItem(workItem) = line.key}),
         rockets |-> RocketsOfLine(line, now),
         spilledWorkItemIds |-> idsAt(OpenWorkItems, [kind |-> "spilled", lineKey |-> line.key]),
         parkedWorkItemIds |-> [parkedTank \in DOMAIN line.parkedTanks |->
            idsAt(OpenWorkItems, [kind |-> "parked", lineKey |-> line.key, parkedTank |-> parkedTank])],
         storage |-> StoredWorkItems(line, now)]

\* Everything the page needs to draw the floor as it stands now. Left out here: that the page may ask for the work items released since a moment only.
\* @code backend/crates/domain/src/computed/served_floor/floor_snapshot.rs::floor_snapshot
\* @computed_only
FloorSnapshot(now) ==
    LET countOpenIn(kinds) == Cardinality({workItem \in OpenWorkItems : PositionOfWorkItem(workItem).kind \in kinds})
        lines == floorConfiguration.lines
    IN  [lineFloors |-> [position \in DOMAIN lines |-> LineFloor(lines[position], now)],
         featureProgresses |-> ProgressOfFeatures(now),
         releasedWorkItemCount |->
            Cardinality({workItem \in WorkItems : LineThatReleasedWorkItem(workItem) # None}),
         openWorkItemCount |-> Cardinality(OpenWorkItems),
         parkedWorkItemCount |-> countOpenIn({"parked"}),
         offFloorWorkItemCount |-> countOpenIn({"spilled", "on_no_line"}),
         orePatches |-> OrePatches]

\* The floor the page is given at this moment, or none while the configuration in force has a fault.
\* @code backend/crates/application/src/queries/served_floor.rs::served_floor
ServedFloor(now) ==
    IF FloorConfigurationIsSound THEN FloorSnapshot(now) ELSE None
================================================================================
