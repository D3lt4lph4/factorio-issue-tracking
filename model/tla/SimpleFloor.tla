------------------------------ MODULE SimpleFloor ------------------------------
(* The floor as a person reasons with it: lines hold work items, and an open   *)
(* work item that no line holds is ore. Why a work item is where it is, is not *)
(* told here; DetailedFloor.tla tells it and is checked against this module.   *)
(* It mirrors no single Rust file: it is what the product promises.            *)
EXTENDS Naturals, FiniteSets

CONSTANTS
    WorkItemIds,    \* Every work item that can ever be on the floor, by its id.
    LineKeys        \* Every line that can ever stand on the floor, by its key.

VARIABLES
    workItemsOnFloor,   \* The open work items known to the floor.
    workItemsOfLine,    \* For each line that stands now, the work items it holds.
    ore                 \* The open work items that no line holds.

vars == <<workItemsOnFloor, workItemsOfLine, ore>>

\* The name of the place that is not a line.
\* @checking
Ore == "ore"

ASSUME Ore \notin LineKeys

\* The lines that stand on the floor now; a saved configuration can change them.
StandingLines == DOMAIN workItemsOfLine

\* The places a work item can be put in now: a standing line, or the ore.
Places == StandingLines \cup {Ore}

\* A floor always has at least one line; at the start it knows no work item.
Init ==
    /\ workItemsOnFloor = {}
    /\ \E lines \in SUBSET LineKeys \ {{}} : workItemsOfLine = [line \in lines |-> {}]
    /\ ore = {}

\* The work item is taken out of wherever it was and put in this place only.
Put(workItem, place) ==
    /\ workItemsOfLine' = [line \in StandingLines |->
            (workItemsOfLine[line] \ {workItem}) \cup (IF line = place THEN {workItem} ELSE {})]
    /\ ore' = (ore \ {workItem}) \cup (IF place = Ore THEN {workItem} ELSE {})

\* An open work item the floor did not show appears in one place: it is new, or it was reopened.
Arrive(workItem, place) ==
    /\ workItem \notin workItemsOnFloor
    /\ workItemsOnFloor' = workItemsOnFloor \cup {workItem}
    /\ Put(workItem, place)

\* One work item goes from its place to another.
Move(workItem, place) ==
    /\ workItem \in workItemsOnFloor
    /\ workItemsOnFloor' = workItemsOnFloor
    /\ Put(workItem, place)

\* A work item is closed and stands on the floor no more.
Leave(workItem) ==
    /\ workItem \in workItemsOnFloor
    /\ workItemsOnFloor' = workItemsOnFloor \ {workItem}
    /\ workItemsOfLine' = [line \in StandingLines |-> workItemsOfLine[line] \ {workItem}]
    /\ ore' = ore \ {workItem}

\* Every way to put some of these work items on these lines, none on two lines.
Arrangements(lines, workItems) ==
    {heldWorkItems \in [lines -> SUBSET workItems] :
        \A line, otherLine \in lines :
            line # otherLine => heldWorkItems[line] \cap heldWorkItems[otherLine] = {}}

\* The owner saves a configuration: lines may appear and disappear, and any number of work items change place at once,
\* but none arrives and none is lost: those put on no line are ore.
RearrangeFloor ==
    /\ workItemsOnFloor' = workItemsOnFloor
    /\ \E lines \in SUBSET LineKeys \ {{}} : workItemsOfLine' \in Arrangements(lines, workItemsOnFloor)
    /\ ore' = {workItem \in workItemsOnFloor :
            \A line \in DOMAIN workItemsOfLine' : workItem \notin workItemsOfLine'[line]}

\* The only ways the floor changes.
Next ==
    \/ RearrangeFloor
    \/ \E workItem \in WorkItemIds :
        \/ \E place \in Places : Arrive(workItem, place) \/ Move(workItem, place)
        \/ Leave(workItem)

Spec == Init /\ [][Next]_vars

\* Lines and ore hold known work items only, and at least one line stands.
TypeOk ==
    /\ workItemsOnFloor \subseteq WorkItemIds
    /\ StandingLines \subseteq LineKeys
    /\ StandingLines # {}
    /\ \A line \in StandingLines : workItemsOfLine[line] \subseteq workItemsOnFloor
    /\ ore \subseteq workItemsOnFloor

\* The places where a work item is found when every line and the ore are searched.
PlacesHolding(workItem) ==
    {line \in StandingLines : workItem \in workItemsOfLine[line]}
        \cup (IF workItem \in ore THEN {Ore} ELSE {})

\* Every open work item is in exactly one place: never on two lines, never both on a line and in the ore, never lost.
ExactlyOnePlace ==
    \A workItem \in workItemsOnFloor : Cardinality(PlacesHolding(workItem)) = 1
================================================================================
