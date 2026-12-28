------------------------------- MODULE FloorPlan -------------------------------
(* The configuration once it has passed every check: the floor plan.           *)
EXTENDS ChecksOfConfiguration

\* The configuration in force once it has passed every check, as the page draws it: what the rules of the floor read. None before.
\* @code backend/crates/domain/src/computed/floor_plan.rs::FloorPlan
FloorPlan ==
    IF FloorConfigurationIsSound THEN floorConfiguration ELSE None
================================================================================
