-------------------------------- MODULE Actions --------------------------------
(* The ways the state changes.                                                 *)
EXTENDS ActionsOnFloorConfiguration, ActionsOnCopyOfGitlab, ActionsOnSyncRuns

\* Nothing was ever saved, read or started.
Init ==
    /\ floorConfiguration = None
    /\ syncedWorkItems = {}
    /\ features = {}
    /\ lastReadingsOfGitlab = {}
    /\ syncRuns = {}

\* The only ways the state changes.
Next ==
    \/ ImportFirstConfiguration
    \/ SaveConfiguration
    \/ StartSyncRun
    \/ SaveSyncedWorkItem
    \/ SaveOpenFeatures
    \/ NoteReadingOfGitlab
    \/ EndSyncRun
    \/ FailInterruptedSyncRuns
    \/ FillWithSampleWorkItems

Spec == Init /\ [][Next]_vars
================================================================================
