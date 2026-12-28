--------------------------- MODULE InvariantsOfShape ---------------------------
(* What must always be true of the shape of everything that is kept.           *)
EXTENDS CopyingFromGitlab

\* What is kept always has the shape written in this model, and no work item, merge request, feature or sync run is kept twice.
\* @invariant
TypeOk ==
    /\ floorConfiguration \in FloorConfiguration \cup {None}
    /\ syncedFloor \in SyncedFloor
    /\ lastReadingsOfGitlab \subseteq LastReadingOfGitlab
    /\ syncRuns \subseteq SyncRun
    /\ HaveDifferentIds(syncedFloor.workItems)
    /\ HaveDifferentIds(syncedFloor.mergeRequests)
    /\ HaveDifferentIds(syncedFloor.features)
    /\ HaveDifferentIds(syncRuns)
================================================================================
