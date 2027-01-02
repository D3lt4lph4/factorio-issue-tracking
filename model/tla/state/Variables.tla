------------------------------- MODULE Variables -------------------------------
(* What the back end keeps, and what is taken for granted about the outside.   *)
EXTENDS PartsOfSyncedFloor

CONSTANT
    GitlabIsConfigured      \* TRUE when the program was given the address and the token of GitLab.

VARIABLES
    \* The configuration in force, which is the newest one saved: factories, lines with their main label and restriction, the priority between main labels, clients, checks, and what is read from GitLab. It is none before the first one.
    \* @code backend/crates/domain/src/computed/floor_plan.rs::FloorPlan
    \* @code backend/crates/application/src/configuration_in_force.rs::ConfigurationInForce
    \* @code backend/crates/application/src/ports/repositories/floor_configuration_repository.rs::SavedFloorConfiguration
    \* @served owner
    floorConfiguration,
    \* The work items copied from GitLab, each with its label changes, its merge requests and its feature memberships.
    \* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/synced_work_item.rs::save
    syncedWorkItems,
    \* The features copied from GitLab. They are kept apart from the work items, since one feature has many and stays when none names it any more.
    \* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/feature.rs::upsert
    \* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/feature.rs::all
    features,
    \* For each group and project that was read, the start of the last sync run that read it to the end.
    \* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/gitlab_scope_part.rs::last_read_at
    lastReadingsOfGitlab,
    \* Every copying from GitLab ever started, with whether it is running, succeeded or failed.
    \* @code backend/crates/domain/src/aggregates/sync_run.rs::SyncRun
    \* @code backend/crates/application/src/use_cases/queries/sync_runs.rs::sync_runs
    \* @code backend/crates/application/src/use_cases/queries/sync_run.rs::sync_run
    \* @served owner
    syncRuns

vars == <<floorConfiguration, syncedWorkItems, features, lastReadingsOfGitlab, syncRuns>>

--------------------------------------------------------------------------------
(* What is taken for granted about the outside *)

\* The database returns what was saved, and only this program writes to it.
\* @assumption

\* Only one copy of this program runs on a database at a time: a second one never works beside the first.
\* @assumption OnlyOneCopyRuns
\* @code backend/crates/application/src/ports/program_lock.rs::ProgramLock
\* @code backend/crates/infrastructure/postgres/src/program_lock.rs::take
\* @code backend/crates/back_end/src/main.rs::run
\* @test backend/crates/infrastructure/postgres/tests/program_lock.rs::of_two_copies_that_start_at_the_same_moment_only_one_runs
\* @test backend/crates/back_end/tests/second_copy_of_the_program.rs::a_second_copy_stops_and_says_that_one_is_running

\* The configuration stored when the program starts passes every check of the version that starts. Another one can only come from outside, written into the database by hand or saved by an earlier version whose checks were weaker, and the program does not start on it.
\* @assumption StoredConfigurationPassesTheChecks
\* @code backend/crates/application/src/use_cases/processes/start_up/stored_or_imported_configuration.rs::stored_or_imported_configuration
\* @test backend/crates/application/src/use_cases/processes/start_up.rs::a_start_on_a_stored_configuration_with_a_fault_stops_and_tells_the_fault

\* GitLab serves a change of a work item at most ten minutes late, and serves all of its label changes.
\* @assumption

\* Two different features never have the same id, those kept from before the configuration changed its way of finding them included: no label is the number of an epic. The id of a parent can be that of an epic: this no longer holds once the program reads parents, which it does not yet.
\* @assumption

\* The clock does not go backwards.
\* @assumption

\* A work item deleted in GitLab, or no longer in a group or project that is read, may stay on the floor: nothing removes it.
\* @assumption
================================================================================
