--------------------------- MODULE InvariantsOfFloor ---------------------------
(* What must always be true of the floor.                                      *)
EXTENDS ChecksOfConfiguration, OrePatches

\* A work item is held by at most one line.
\* @invariant
\* @test backend/crates/flow/tests/invariants/at_most_one_line.rs::a_work_item_is_held_by_at_most_one_line
AtMostOneLine ==
    FloorConfigurationIsSound =>
        \A workItem \in syncedFloor.workItems :
            IsTakenByAtMostOneLine(floorConfiguration, WorkItemWithClient(workItem))

\* The line shown to hold a work item is the one that takes it by its main label and restriction, and none is shown when none takes it. A work item that a line takes is never left without one.
\* @invariant
\* @test backend/crates/flow/tests/invariants/held_by_the_line_that_takes_it.rs::a_work_item_is_held_by_the_line_that_takes_it
HoldingLineTakesWorkItem ==
    FloorConfigurationIsSound =>
        \A workItem \in syncedFloor.workItems :
            IsHeldByLineTakingIt(floorConfiguration, WorkItemWithClient(workItem))

\* When the ore is shown, an open work item is seen in exactly one place: at a place of its line, spilled beside it, or in the ore.
\* @invariant
\* @test backend/crates/flow/tests/invariants/exactly_one_place.rs::an_open_work_item_is_in_exactly_one_place
ExactlyOnePlace ==
    (FloorConfigurationIsSound /\ floorConfiguration.oreFactoryName # None) =>
        \A workItem \in OpenWorkItems :
            LET placesOnLine == {position \in {PositionOfWorkItem(workItem)} : position.kind # "on_no_line"}
                patchesHoldingIt == {patch \in OrePatches :
                    \E oreWorkItem \in patch.oreWorkItems : oreWorkItem.workItem = workItem}
            IN  Cardinality(placesOnLine) + Cardinality(patchesHoldingIt) = 1

\* Every work item in the ore says why no line holds it.
\* @invariant
\* @test backend/crates/flow/tests/invariants/ore_has_a_reason.rs::a_work_item_in_the_ore_says_why_no_line_holds_it
OreHasReason ==
    FloorConfigurationIsSound =>
        \A patch \in OrePatches : \A oreWorkItem \in patch.oreWorkItems :
            oreWorkItem.noLineReason.kind \in
                {"no_main_label", "main_labels_without_priority", "not_taken_by_lines_of_main_label"}
================================================================================
