-------------------------- MODULE ProgressOfFeatures ---------------------------
(* How far the features are.                                                   *)
EXTENDS AgeOfWorkItem

\* The features that have a card: those not closed at their source.
\* @code backend/crates/domain/src/computed/place_of_work_item/work_item_with_history.rs::shown_features
ShownFeatures == {feature \in features : feature.state # "closed"}

\* For each feature not closed, how many of its work items are released, open or not started, and where it is stuck. It is stuck once a work item has been at a step for more than twice the days expected, at the step of the one that is the most times over.
\* @code backend/crates/domain/src/computed/progress_of_features.rs::feature_progresses
ProgressOfFeatures(now) ==
    LET membersOf(feature) == {workItem \in WorkItems :
            [workItemId |-> workItem.id, featureId |-> feature.id] \in FeatureMemberships}
        membersIn(feature, kinds) == {workItem \in membersOf(feature) :
            IsOpen(workItem) /\ PositionOfWorkItem(workItem).kind \in kinds}
        notStartedKinds == {"in_storage", "parked", "spilled", "on_no_line"}
        isBeyondTwiceExpected(workItem) ==
            LET age == AgeOfWorkItem(workItem, now)
            IN  age.minutesInStep > 2 * age.expectedDays * MinutesPerDay
        linePosition(workItem) == CHOOSE position \in DOMAIN floorConfiguration.lines :
            floorConfiguration.lines[position].key = PositionOfWorkItem(workItem).lineKey
        standsBefore(workItem, otherWorkItem) ==
            \/ linePosition(workItem) < linePosition(otherWorkItem)
            \/ /\ linePosition(workItem) = linePosition(otherWorkItem)
               /\ PositionOfWorkItem(workItem).step <= PositionOfWorkItem(otherWorkItem).step
        isAtLeastAsLate(workItem, otherWorkItem) ==
            LET timesExpected == AgeOfWorkItem(workItem, now).minutesInStep
                    * AgeOfWorkItem(otherWorkItem, now).expectedDays
                otherTimesExpected == AgeOfWorkItem(otherWorkItem, now).minutesInStep
                    * AgeOfWorkItem(workItem, now).expectedDays
            IN  \/ timesExpected > otherTimesExpected
                \/ timesExpected = otherTimesExpected /\ standsBefore(workItem, otherWorkItem)
        latest(workItems) == CHOOSE workItem \in workItems : \A otherWorkItem \in workItems :
            isAtLeastAsLate(workItem, otherWorkItem)
        stuckAt(workItems) ==
            IF \E workItem \in workItems : isBeyondTwiceExpected(workItem)
            THEN LET position == PositionOfWorkItem(latest(workItems))
                 IN  [lineKey |-> position.lineKey, step |-> position.step]
            ELSE None
    IN  {[featureId |-> feature.id,
          releasedWorkItemCount |->
            Cardinality({workItem \in membersOf(feature) : LineThatReleasedWorkItem(workItem) # None}),
          openWorkItemCount |-> Cardinality(membersIn(feature, notStartedKinds \cup {"at_step"})),
          notStartedWorkItemCount |-> Cardinality(membersIn(feature, notStartedKinds)),
          stuckAt |-> stuckAt(membersIn(feature, {"at_step"}))] : feature \in ShownFeatures}
================================================================================
