----------------------- MODULE InvariantsOfConfiguration -----------------------
(* What must always be true of the configuration in force: it has no fault,    *)
(* and what a configuration without a fault promises.                          *)
EXTENDS ChecksOfConfiguration, PlaceOfWorkItem

\* The configuration in force has no fault.
\* @invariant
\* @test backend/crates/back_end/tests/stored_floor_configuration.rs::a_refused_configuration_is_not_stored
\* @test backend/crates/application/src/use_cases/processes/start_up.rs::a_start_on_a_stored_configuration_with_a_fault_stops_and_tells_the_fault
ConfigurationInForceHasNoFault ==
    floorConfiguration # None => FaultsOfFloorConfiguration = {}

\* No two factories have the same name or stand in the same zone.
\* @invariant
\* @test backend/crates/domain/tests/invariants/factories_told_apart.rs::no_two_factories_have_the_same_name_or_zone
FactoriesToldApart ==
    FloorConfigurationIsSound =>
        \A position, otherPosition \in DOMAIN floorConfiguration.factories :
            position # otherPosition =>
                /\ floorConfiguration.factories[position].name # floorConfiguration.factories[otherPosition].name
                /\ floorConfiguration.factories[position].zone # floorConfiguration.factories[otherPosition].zone

\* Every line stands in a factory that exists, and every factory has a line.
\* @invariant
\* @test backend/crates/domain/tests/invariants/lines_and_factories_match.rs::every_line_stands_in_a_factory_that_exists_and_every_factory_has_a_line
LinesAndFactoriesMatch ==
    FloorConfigurationIsSound =>
        {line.factoryName : line \in Members(floorConfiguration.lines)}
            = {factory.name : factory \in Members(floorConfiguration.factories)}

\* Every line has a main label, which is not blank.
\* @invariant
\* @test backend/crates/domain/tests/invariants/every_line_has_a_main_label.rs::every_line_has_a_main_label_which_is_not_blank
EveryLineHasMainLabel ==
    FloorConfigurationIsSound => \A line \in Members(floorConfiguration.lines) : line.mainLabel # None

\* Within one line, a label belongs to one step, exit, storage or parked tank only.
\* @invariant
\* @test backend/crates/domain/tests/invariants/one_place_per_label_in_a_line.rs::within_a_line_a_label_belongs_to_one_place_only
OnePlacePerLabelInLine ==
    FloorConfigurationIsSound =>
        \A line \in Members(floorConfiguration.lines) :
            Cardinality(Members(LabelUses(line))) = Len(LabelUses(line))

\* Every label in the priority list is the main label of a line and is listed once.
\* @invariant
\* @test backend/crates/domain/tests/invariants/priority_lists_main_labels_once.rs::the_priority_lists_only_main_labels_of_lines_each_once
PriorityListsMainLabelsOnce ==
    FloorConfigurationIsSound =>
        /\ Members(floorConfiguration.mainLabelPriority)
            \subseteq {line.mainLabel : line \in Members(floorConfiguration.lines)}
        /\ Cardinality(Members(floorConfiguration.mainLabelPriority)) = Len(floorConfiguration.mainLabelPriority)

\* Going from a line to the one it feeds, and so on, always reaches a line that ends.
\* @invariant
\* @test backend/crates/domain/tests/invariants/feeds_never_loops.rs::following_feeds_from_line_to_line_never_loops
FeedsNeverLoops == FloorConfigurationIsSound => LinesWhoseFeedsLoop = {}

\* A line that feeds another names one that exists.
\* @invariant
\* @test backend/crates/domain/tests/invariants/feeds_name_existing_lines.rs::a_line_that_feeds_another_names_one_that_exists
FeedsNameExistingLines ==
    FloorConfigurationIsSound =>
        {line.feeds : line \in Members(floorConfiguration.lines)}
            \subseteq {line.key : line \in Members(floorConfiguration.lines)} \cup {None}

\* A line feeds only a line of its own factory.
\* @invariant
\* @test backend/crates/domain/tests/invariants/feeds_stays_in_one_factory.rs::a_line_feeds_only_a_line_of_its_own_factory
FeedsStaysInOneFactory ==
    FloorConfigurationIsSound =>
        \A line \in Members(floorConfiguration.lines) :
            line.feeds # None => LineWithKey(line.feeds).factoryName = line.factoryName

\* A line restricted to a client names one that the configuration lists.
\* @invariant
\* @test backend/crates/domain/tests/invariants/restrictions_name_listed_clients.rs::a_line_restricted_to_a_client_names_one_that_is_listed
RestrictionsNameListedClients ==
    FloorConfigurationIsSound =>
        {line.only.client : line \in Members(floorConfiguration.lines)}
            \subseteq {client.key : client \in Members(floorConfiguration.clients)} \cup {None}

\* A check on work items applies to all lines or to one that exists.
\* @invariant
\* @test backend/crates/domain/tests/invariants/checks_apply_to_existing_lines.rs::a_check_applies_to_all_lines_or_to_one_that_exists
ChecksApplyToExistingLines ==
    FloorConfigurationIsSound =>
        {check.appliesTo : check \in Members(floorConfiguration.checks)}
            \subseteq {line.key : line \in Members(floorConfiguration.lines)} \cup {AllLines}

\* The ore, when it is shown, lies in a factory that exists.
\* @invariant
\* @test backend/crates/domain/tests/invariants/ore_lies_in_existing_factory.rs::the_ore_lies_in_a_factory_that_exists
OreLiesInExistingFactory ==
    FloorConfigurationIsSound =>
        \/ floorConfiguration.oreFactoryName = None
        \/ \E factory \in Members(floorConfiguration.factories) :
            factory.name = floorConfiguration.oreFactoryName
================================================================================
