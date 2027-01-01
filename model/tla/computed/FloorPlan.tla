------------------------------- MODULE FloorPlan -------------------------------
(* The configuration once it has passed every check: the floor plan.           *)
EXTENDS ChecksOfConfiguration

\* The configuration in force once it has passed every check, as the page draws it: what the rules of the floor read. None before.
\* @code backend/crates/domain/src/computed/floor_plan.rs::FloorPlan
\* @code backend/crates/domain/src/computed/floor_plan/line_plan.rs::LinePlan
\* @code backend/crates/domain/src/computed/floor_plan/line_destination.rs::LineDestination
\* @code backend/crates/domain/src/computed/floor_plan/step_plan.rs::StepPlan
\* @code backend/crates/domain/src/computed/floor_plan/storage_plan.rs::StoragePlan
\* @code backend/crates/domain/src/computed/floor_plan/parked_tank_plan.rs::ParkedTankPlan
\* @code backend/crates/domain/src/computed/floor_plan/exit_plan.rs::ExitPlan
\* @code backend/crates/domain/src/computed/floor_plan/factory_plan.rs::FactoryPlan
\* @code backend/crates/domain/src/computed/floor_plan/zone.rs::Zone
\* @code backend/crates/domain/src/computed/floor_plan/feature_source_plan.rs::FeatureSourcePlan
\* @served owner
FloorPlan ==
    IF FloorConfigurationIsSound THEN floorConfiguration ELSE None
================================================================================
