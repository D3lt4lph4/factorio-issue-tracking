------------------------------- MODULE Variables -------------------------------
(* What the back end keeps, and what is taken for granted about the outside.   *)
EXTENDS PartsOfSyncedFloor

CONSTANT
    GitlabIsConfigured      \* TRUE when the program was given the address and the token of GitLab.

VARIABLES
    \* The configuration in force, which is the newest one saved: factories, lines with their main label and restriction, the priority between main labels, clients, checks, and what is read from GitLab. It is none before the first one.
    \* @code backend/crates/domain/src/floor_configuration.rs::FloorConfiguration
    \* @code backend/crates/api/src/configuration_in_force.rs::ConfigurationInForce
    \* @code backend/crates/store/src/floor_configuration.rs::SavedFloorConfiguration
    floorConfiguration,
    \* The work items copied from GitLab, with their label changes, their merge requests, the features and which work items belong to them.
    \* @code backend/crates/domain/src/synced_floor.rs::SyncedFloor
    syncedFloor,
    \* For each group and project that was read, the start of the last sync run that read it to the end.
    \* @code backend/crates/store/src/gitlab_scope_part.rs::last_read_at
    lastReadingsOfGitlab,
    \* Every copying from GitLab ever started, with whether it is running, succeeded or failed.
    \* @code backend/crates/domain/src/sync_run.rs::SyncRun
    syncRuns

vars == <<floorConfiguration, syncedFloor, lastReadingsOfGitlab, syncRuns>>

--------------------------------------------------------------------------------
(* What is taken for granted about the outside *)

\* The database returns what was saved, and only this program writes to it.
\* @assumption

\* GitLab serves a change of a work item at most ten minutes late, and serves all of its label changes.
\* @assumption

\* The clock does not go backwards.
\* @assumption

\* A work item deleted in GitLab, or no longer in a group or project that is read, may stay on the floor: nothing removes it.
\* @assumption
================================================================================
