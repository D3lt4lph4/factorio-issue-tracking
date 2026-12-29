---------------------- MODULE ActionsOnFloorConfiguration ----------------------
(* The ways the floor configuration changes.                                   *)
EXTENDS ChecksOfConfiguration

\* The owner can write any configuration; a run of TLC puts a few in this place.
\* @checking
ConfigurationsThatCanBeWritten == FloorConfiguration

\* At its start, the program saves the configuration written in the file `factory.yaml`. No configuration was ever saved, and the one in the file passes every check.
\* @code backend/crates/application/src/use_cases/commands/floor_configuration/import_first_configuration.rs::import_first_configuration
\* @actor program
ImportFirstConfiguration ==
    /\ floorConfiguration = None
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedWorkItems, features, lastReadingsOfGitlab, syncRuns>>

\* The owner replaces the floor configuration. Every check of the configuration passes.
\* @code backend/crates/application/src/use_cases/commands/floor_configuration/save_configuration.rs::save_configuration
\* @actor owner
\* @one_step Once a configuration is in force there always is one, so its condition cannot become false between a look and the save.
SaveConfiguration ==
    /\ floorConfiguration # None
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedWorkItems, features, lastReadingsOfGitlab, syncRuns>>

================================================================================
