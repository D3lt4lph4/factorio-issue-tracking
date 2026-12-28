------------------------- MODULE ChecksOfConfiguration -------------------------
(* The checks of the configuration.                                            *)
EXTENDS Variables, LineOfWorkItem, FiniteSets

\* The factories without a name or a zone, and those that share one. Each is told by its place in the list. The code takes two names that differ only by capitals for the same; here they are one text.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_factories.rs::validate_factories
FaultsOfFactories ==
    LET factories == floorConfiguration.factories
    IN  {position \in DOMAIN factories :
            \/ factories[position].name = None
            \/ factories[position].zone = None
            \/ \E earlierPosition \in 1..(position - 1) :
                \/ factories[earlierPosition].name = factories[position].name
                \/ factories[earlierPosition].zone = factories[position].zone}

\* The lines with something wrong in them, without looking at the others, for example no step or no main label.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_line.rs::validate_line
FaultsOfLineAlone ==
    LET isUnnamedOrUnlabelled(part) == part.name = None \/ part.label = None
    IN  {line \in Members(floorConfiguration.lines) :
            \/ line.key = AllLines
            \/ line.factoryName = None
            \/ line.mainLabel = None
            \/ line.steps = <<>>
            \/ \E step \in Members(line.steps) :
                isUnnamedOrUnlabelled(step) \/ step.placeCount < 1 \/ step.expectedDays <= 0
            \/ \E part \in Members(line.exits) \cup Members(line.parkedTanks) : isUnnamedOrUnlabelled(part)
            \/ line.storage # None /\ (isUnnamedOrUnlabelled(line.storage) \/ line.storage.capacity = 0)
            \/ line.feeds # None /\ line.shipsBy # None}

\* The labels a line gives to its steps, then to its exits, its storage and its parked tanks, in that order.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_line/validate_labels_of_line.rs::label_uses
LabelUses(line) ==
    LET labelsOf(parts) == [position \in DOMAIN parts |-> parts[position].label]
    IN  labelsOf(line.steps)
            \o labelsOf(line.exits)
            \o (IF line.storage = None THEN <<>> ELSE <<line.storage.label>>)
            \o labelsOf(line.parkedTanks)

\* The labels that one line gives to two of its steps, exits, storage and parked tanks. Each comes with the key of the line.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_line/validate_labels_of_line.rs::validate_labels_of_line
LabelsUsedTwiceInLine ==
    UNION {
        {<<line.key, LabelUses(line)[position]>> : position \in
            {laterPosition \in DOMAIN LabelUses(line) : \E earlierPosition \in 1..(laterPosition - 1) :
                LabelUses(line)[earlierPosition] = LabelUses(line)[laterPosition]}} :
        line \in Members(floorConfiguration.lines)}

\* The keys of the lines from which going to the line fed, and so on, never reaches a line that ends.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_feeds.rs::feeds_loop
LinesWhoseFeedsLoop ==
    LET lines == Members(floorConfiguration.lines)
        feedOneAnother(lineKeys) == \A line \in lines : line.key \in lineKeys => line.feeds \in lineKeys
    IN  UNION {lineKeys \in SUBSET {line.key : line \in lines} : feedOneAnother(lineKeys)}

\* The lines that feed themselves or a line that does not exist, and the loops of lines feeding one another. Each line is told by its key.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_feeds.rs::validate_feeds
FaultsOfFeeds ==
    LET lines == Members(floorConfiguration.lines)
        lineKeys == {line.key : line \in lines}
    IN  {line.key : line \in {feedingLine \in lines :
            feedingLine.feeds # None /\ feedingLine.feeds \notin lineKeys}}
        \cup LinesWhoseFeedsLoop

\* The lines in a factory that does not exist, the factories without a line, and the lines feeding a line of another factory.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_line_factories.rs::validate_line_factories
FaultsBetweenLinesAndFactories ==
    LET lines == Members(floorConfiguration.lines)
        factoryNames == {factory.name : factory \in Members(floorConfiguration.factories)}
        feedsAnotherFactory(line) ==
            \E fedLine \in lines : fedLine.key = line.feeds /\ fedLine.factoryName # line.factoryName
    IN  {<<"line in an unknown factory", line.key>> :
            line \in {anyLine \in lines : anyLine.factoryName \notin factoryNames}}
        \cup {<<"factory without a line", factoryName>> :
            factoryName \in factoryNames \ {line.factoryName : line \in lines}}
        \cup {<<"line feeding another factory", line.key>> :
            line \in {anyLine \in lines : feedsAnotherFactory(anyLine)}}

\* The lines restricted to a client that the configuration does not list.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_clients.rs::validate_line_clients
LinesForUnknownClient ==
    {line \in Members(floorConfiguration.lines) :
        /\ line.only.client # None
        /\ \A client \in Members(floorConfiguration.clients) : client.key # line.only.client}

\* The checks on work items that apply neither to all lines nor to a line that exists.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_checks.rs::validate_check_scopes
ChecksForUnknownLine ==
    {check \in Members(floorConfiguration.checks) :
        /\ check.appliesTo # AllLines
        /\ \A line \in Members(floorConfiguration.lines) : line.key # check.appliesTo}

\* The lines that are sound but cannot be drawn in a factory whose lines run that way. Lines that run to the right cannot ship by train or be in a group; lines that run up or down cannot feed one another.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_drawing_limits.rs::validate_drawing_limits
LinesTheFloorCannotDraw ==
    LET lines == Members(floorConfiguration.lines)
        cannotBeDrawnIn(factory, line) ==
            IF factory.flows = "right"
            THEN line.shipsBy = "train" \/ line.group # None
            ELSE \E fedLine \in lines : fedLine.key = line.feeds /\ fedLine.factoryName = factory.name
    IN  {line \in lines : \E factory \in Members(floorConfiguration.factories) :
            factory.name = line.factoryName /\ cannotBeDrawnIn(factory, line)}

\* The factory the ore lies in, none when no ore is shown, or why it cannot lie where the configuration says.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_ore.rs::validate_ore
FactoryOfTheOre ==
    LET oreFactoryName == floorConfiguration.oreFactoryName
        oreFactories == {factory \in Members(floorConfiguration.factories) : factory.name = oreFactoryName}
    IN  CASE oreFactoryName = None -> [outcome |-> "ok", factoryName |-> None]
          [] oreFactoryName # None /\ oreFactories = {} ->
                [outcome |-> "err", fault |-> "ore in an unknown factory"]
          [] oreFactoryName # None /\ oreFactories # {} ->
                IF \A factory \in oreFactories : factory.flows = "right"
                THEN [outcome |-> "ok", factoryName |-> oreFactoryName]
                ELSE [outcome |-> "err", fault |-> "ore in a factory whose lines run up or down"]

\* Everything wrong in a configuration, each fault with its place, or none when it may be in force. Left out here: the faults of the GitLab paths, of the way features are found, of a client alone and of a check alone.
\* @code backend/crates/domain/src/computed/checks_of_configuration/validate_floor_configuration.rs::validate_floor_configuration
FaultsOfFloorConfiguration ==
    LET lines == floorConfiguration.lines
        faultWhen(isWrong, fault) == IF isWrong THEN {<<fault>>} ELSE {}
        faultsAt(kind, places) == {<<kind, place>> : place \in places}
    IN  faultWhen(floorConfiguration.factories = <<>>, "no factory")
        \cup faultWhen(lines = <<>>, "no line")
        \cup faultsAt("factory", FaultsOfFactories)
        \cup faultsAt("line alone", FaultsOfLineAlone)
        \cup faultsAt("label used twice in a line", LabelsUsedTwiceInLine)
        \cup faultWhen(~ValidateMainLabels(lines), "clashing lines")
        \cup faultWhen(~ValidateMainLabelPriority(floorConfiguration.mainLabelPriority, lines), "priority")
        \cup faultsAt("feeds", FaultsOfFeeds)
        \cup faultsAt("lines and factories", FaultsBetweenLinesAndFactories)
        \cup faultsAt("unknown client", LinesForUnknownClient)
        \cup faultsAt("unknown line of a check", ChecksForUnknownLine)
        \cup faultsAt("line that cannot be drawn", LinesTheFloorCannotDraw)
        \cup faultWhen(FactoryOfTheOre.outcome = "err", "ore")

\* There is a configuration in force, and it has no fault.
\* @code backend/crates/application/src/configuration_in_force.rs::current_floor_configuration
FloorConfigurationIsSound == floorConfiguration # None /\ FaultsOfFloorConfiguration = {}
================================================================================
