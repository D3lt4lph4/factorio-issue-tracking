--------------------------- MODULE InvariantsOfShape ---------------------------
(* What must always be true of the shape of everything that is kept.           *)
EXTENDS CopyingFromGitlab

\* What is kept always has the shape written in this model, no work item, feature or sync run is kept twice, and no work item holds a merge request twice.
\* @invariant
TypeOk ==
    /\ floorConfiguration \in FloorConfiguration \cup {None}
    /\ syncedWorkItems \subseteq SyncedWorkItem
    /\ features \subseteq Feature
    /\ lastReadingsOfGitlab \subseteq LastReadingOfGitlab
    /\ syncRuns \subseteq SyncRun
    /\ HoldEachThingOnce(syncedWorkItems)
    /\ HaveDifferentIds(features)
    /\ HaveDifferentIds(syncRuns)
================================================================================
