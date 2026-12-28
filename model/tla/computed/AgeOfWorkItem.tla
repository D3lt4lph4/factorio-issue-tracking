----------------------------- MODULE AgeOfWorkItem -----------------------------
(* How long a work item has been at its step.                                  *)
EXTENDS PlaceOfWorkItem, WorkingTime

\* How long a work item has been at its step, against the days expected there. It is asked only of a work item at a step.
\* @code backend/crates/domain/src/computed/age_of_work_item.rs::WorkItemAge
AgeOfWorkItem(workItem, now) ==
    LET position == PositionOfWorkItem(workItem)
    IN  [minutesInStep |-> WorkingMinutesBetween(position.enteredAt, now),
         expectedDays |-> LineWithKey(position.lineKey).steps[position.step].expectedDays]
================================================================================
