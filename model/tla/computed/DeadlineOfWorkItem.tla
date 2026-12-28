-------------------------- MODULE DeadlineOfWorkItem ---------------------------
(* Whether a work item will make its deadline.                                 *)
EXTENDS Stations, AgeOfWorkItem

RECURSIVE ExpectedDaysAfterStep(_)

\* The days expected at all the steps after a given one, along the lines fed, until a line that ends. It is asked only of a configuration without a fault, whose feeds never loop.
\* @code backend/crates/flow/src/line_floor/work_item_deadline_status.rs::expected_days_ahead
ExpectedDaysAfterStep(stepAddress) ==
    LET nextStep == NextStep(stepAddress)
    IN  IF nextStep = None
        THEN 0
        ELSE LineWithKey(nextStep.lineKey).steps[nextStep.step].expectedDays + ExpectedDaysAfterStep(nextStep)

\* Whether a work item will make its deadline, by the days expected at the steps ahead of it. The deadline is its due date or else the end of its iteration: it is late once that day is over, at risk when less working time remains than is expected, on track otherwise. It is asked only of a work item at a step.
\* @code backend/crates/flow/src/line_floor/work_item_deadline_status.rs::work_item_deadline_status
DeadlineStatusOfWorkItem(workItem, now) ==
    LET deadline ==
            IF workItem.dueDate # None THEN workItem.dueDate
            ELSE IF workItem.iteration # None THEN workItem.iteration.dueDate
            ELSE None
        endOfDeadline == (deadline + 1) * MinutesPerDay
        position == PositionOfWorkItem(workItem)
        age == AgeOfWorkItem(workItem, now)
        minutesLeftAtItsStep ==
            IF age.minutesInStep < age.expectedDays * MinutesPerDay
            THEN age.expectedDays * MinutesPerDay - age.minutesInStep
            ELSE 0
        minutesAhead == minutesLeftAtItsStep
            + ExpectedDaysAfterStep([lineKey |-> position.lineKey, step |-> position.step]) * MinutesPerDay
    IN  IF deadline = None THEN "no_deadline"
        ELSE IF now >= endOfDeadline THEN "late"
        ELSE IF WorkingMinutesBetween(now, endOfDeadline) < minutesAhead THEN "at_risk"
        ELSE "on_track"
================================================================================
