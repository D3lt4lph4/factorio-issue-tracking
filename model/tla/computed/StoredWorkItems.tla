---------------------------- MODULE StoredWorkItems ----------------------------
(* The work items waiting in the storage of a line, and their priority.        *)
EXTENDS WarningsOfWorkItem, WorkingTime, TLC

\* The number a work item carries after the priority prefix, for example 1 in `priority::1`: the smallest of several, none without one. A number the owner of GitLab wrote with spaces or zeros is left out here.
\* @code backend/crates/domain/src/computed/stored_work_items/work_item_priority.rs::work_item_priority
PriorityOfWorkItem(workItem, priorityPrefix) ==
    LET priorities == {number \in Nat : priorityPrefix \o ToString(number) \in workItem.labels}
    IN  IF priorities = {}
        THEN None
        ELSE CHOOSE priority \in priorities : \A otherPriority \in priorities : priority <= otherPriority

\* The work items waiting in the storage of a line, the highest priority first, and whether there are too many. Of two with the same priority, the longest stored is first; too many is more than the capacity. It is none when the line has no storage.
\* @code backend/crates/domain/src/computed/stored_work_items/storage_floor.rs::storage_floor
StoredWorkItems(line, now) ==
    LET stored == {workItem \in OpenWorkItems :
            LET position == PositionOfWorkItem(workItem)
            IN  position.kind = "in_storage" /\ position.lineKey = line.key}
        priorityOf(workItem) == PriorityOfWorkItem(workItem, line.storage.priorityPrefix)
        enteredAt(workItem) == PositionOfWorkItem(workItem).enteredAt
        hasHigherPriority(workItem, otherWorkItem) ==
            /\ priorityOf(workItem) # None
            /\ priorityOf(otherWorkItem) = None \/ priorityOf(workItem) < priorityOf(otherWorkItem)
        isBefore(workItem, otherWorkItem) ==
            \/ hasHigherPriority(workItem, otherWorkItem)
            \/ /\ priorityOf(workItem) = priorityOf(otherWorkItem)
               /\ \/ enteredAt(workItem) < enteredAt(otherWorkItem)
                  \/ enteredAt(workItem) = enteredAt(otherWorkItem) /\ workItem.id < otherWorkItem.id
        storedWorkItem(workItem) ==
            [workItemId |-> workItem.id,
             priority |-> priorityOf(workItem),
             minutesInStorage |-> WorkingMinutesBetween(enteredAt(workItem), now),
             namesOfFailedChecks |-> NamesOfFailedChecks(line.key, workItem)]
    IN  IF line.storage = None
        THEN None
        ELSE [isOverflowing |-> line.storage.capacity # None /\ Cardinality(stored) > line.storage.capacity,
              workItems |-> [position \in 1..Cardinality(stored) |->
                storedWorkItem(CHOOSE workItem \in stored :
                    Cardinality({otherWorkItem \in stored : isBefore(otherWorkItem, workItem)}) = position - 1)]]
================================================================================
