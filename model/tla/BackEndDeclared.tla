---------------------------- MODULE BackEndDeclared ----------------------------
(* What the back end computes and whose rule is not written in TLA+ yet, only  *)
(* its name. Each is asked with the state it reads, then with the thing it is  *)
(* about, then, where time counts, with the present moment.                    *)
(* No model that TLC checks may extend this module.                            *)

\* The configuration rewritten the way this version of the program writes it; one written by this version stays as it is.
\* @state_function
\* @reads floorConfiguration
\* @code backend/crates/config/src/document_converted_to_this_version.rs::document_converted_to_this_version
CONSTANT ConvertedToThisVersion(_)

\* The line a work item was on when it was closed, told by its labels or, when they were removed, by its label changes.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/line_that_held_closed_work_item.rs::line_that_held_closed_work_item
CONSTANT LineAClosedWorkItemWasOn(_, _, _)

\* The working days between two moments, weekends left out.
\* @state_function
\* @code backend/crates/flow/src/working_days.rs::working_days_between
CONSTANT WorkingDaysBetween(_, _)

\* Whether a work item will make its deadline, by the days expected at the steps ahead of it.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/line_floor/work_item_deadline_status.rs::work_item_deadline_status
CONSTANT DeadlineStatusOfWorkItem(_, _, _, _)

\* What a work item at a step lacks or breaks, for example a merge request the step requires.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/line_floor/work_item_warnings.rs::work_item_warnings
CONSTANT WarningsOfWorkItem(_, _, _)

\* The work items waiting in the storage of a line, the highest priority first, and whether there are too many.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/line_floor/storage_floor.rs::storage_floor
CONSTANT StoredWorkItems(_, _, _, _)

\* For each iteration, the work items closed on a line, as the load of a rocket or a train.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/line_floor/silo.rs::silo
CONSTANT RocketsOfLine(_, _, _, _)

\* For each feature not closed, how many of its work items are released, open or not started, and where it is stuck.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/feature_progress.rs::feature_progresses
CONSTANT ProgressOfFeatures(_, _, _)

\* Everything the page needs to draw the floor as it stands now.
\* @state_function
\* @reads floorConfiguration, syncedFloor
\* @code backend/crates/flow/src/floor_snapshot.rs::floor_snapshot
CONSTANT FloorSnapshot(_, _, _)
================================================================================
