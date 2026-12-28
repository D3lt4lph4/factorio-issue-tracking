------------------------------ MODULE SmallWorld -------------------------------
(* The small world TLC tries: TLC starts here, and reaches the model through   *)
(* BackEnd.tla. Nothing below is part of the model: each BackEnd_*.cfg puts    *)
(* some of these in the place of what has no end there.                        *)
EXTENDS BackEnd, SmallListsOfLines

\* Every number of a run: small ones for ids, counts, days and dates, and the first minute of each day from 0 to 10.
\* @checking
TriedNumbers == 0..10 \cup {day * MinutesPerDay : day \in 0..10}

\* The texts of a run. `AllLines` is among them so that a line can be tried with it as its key, which the checks refuse.
\* @checking
TriedTexts ==
    {"line1", "line2", "line3", "line4", AllLines, "Main", "Side", "Nowhere", "A1", "B1", "name", "haropa", "rouen",
     "product", "title", "priority::"}

\* @checking
TriedLabels ==
    {"cat::dev", "cat::support", "cat::bug", "step::work", "step::review", "place::storage", "place::parked",
     "place::exit", "client::haropa", "priority::1", "priority::2"}

\* In a run a pattern is found in a text when it is that text.
\* @checking
TriedPatternIsFoundIn(pattern, text) == pattern = text

\* In a run, two ways to find features mark a configuration of an earlier version: one is rewritten into a sound configuration, the other into one with a fault.
\* @checking
TriedConversion(configuration) ==
    CASE configuration.featureSource = "parent" -> [configuration EXCEPT !.featureSource = "epic"]
      [] configuration.featureSource = "label_prefix" ->
            [configuration EXCEPT !.featureSource = "epic", !.oreFactoryName = "Nowhere"]
      [] OTHER -> configuration

--------------------------------------------------------------------------------
(* The small world: the parts from which its configurations are made *)

\* @checking
TriedStep(label) == [name |-> "name", label |-> label, placeCount |-> 1, expectedDays |-> 1, requires |-> {}]

\* @checking
TriedPlace(label) == [name |-> "name", label |-> label]

\* @checking
TriedStorage(label) == [name |-> "name", label |-> label, capacity |-> 1, priorityPrefix |-> "priority::"]

\* A line that ends, with one step and nothing beside it.
\* @checking
TriedLine(position) ==
    [key |-> LineKeyAt(position), name |-> "name", factoryName |-> "Main",
     mainLabel |-> <<"cat::dev", "cat::support", "cat::bug">>[position], only |-> Unrestricted,
     steps |-> <<TriedStep("step::work")>>, storage |-> None, parkedTanks |-> <<>>, exits |-> <<>>,
     feeds |-> None, shipsBy |-> None, group |-> None]

\* @checking
MainFactory == [name |-> "Main", zone |-> "A1", flows |-> "right"]

\* @checking
SideFactory == [name |-> "Side", zone |-> "B1", flows |-> "right"]

\* The first is told by a label and by its projects, the second by its projects only.
\* @checking
TriedClients ==
    <<[key |-> "haropa", name |-> "name", label |-> "client::haropa", projects |-> {<<"haropa">>}],
      [key |-> "rouen", name |-> "name", label |-> None, projects |-> {<<"rouen">>}]>>

\* One factory with one line, and nothing wrong.
\* @checking
PlainConfiguration ==
    [gitlab |-> [groups |-> <<<<"haropa">>>>, projects |-> <<>>],
     featureSource |-> "epic",
     factories |-> <<MainFactory>>,
     lines |-> <<TriedLine(1)>>,
     mainLabelPriority |-> <<>>,
     checks |-> <<>>,
     clients |-> TriedClients,
     oreFactoryName |-> "Main"]

--------------------------------------------------------------------------------
(* The small world: which line takes a work item, with every restriction *)

\* Every list of one to three lines with two main labels and any restriction, with every priority.
\* @checking
ConfigurationsOfEveryRestriction ==
    LET mainLabels == {"cat::dev", "cat::support"}
        written(lines) == [position \in DOMAIN lines |->
            [TriedLine(position) EXCEPT !.mainLabel = lines[position].mainLabel, !.only = lines[position].only]]
    IN  {[PlainConfiguration EXCEPT !.lines = written(lines), !.mainLabelPriority = mainLabelPriority] :
            lines \in ListsOfLines(mainLabels, LineOnly, 3), mainLabelPriority \in ListsOfMainLabels(mainLabels)}

\* An open work item without a history, in a project of no client.
\* @checking
TriedWorkItem(workItemId) ==
    [id |-> workItemId, projectPath |-> <<"product">>, title |-> "title", description |-> None, labels |-> {},
     state |-> "opened", createdByEmail |-> "false", iteration |-> None, dueDate |-> None,
     createdAt |-> 0, closedAt |-> None]

\* @checking
WithoutHistory(workItem) ==
    [workItem |-> workItem, labelChanges |-> {}, mergeRequests |-> {}, features |-> {}]

\* One work item with every value of what decides its line.
\* @checking
WorkItemsOfEveryRestriction ==
    {WithoutHistory([TriedWorkItem(1) EXCEPT
        !.labels = labels, !.projectPath = projectPath, !.createdByEmail = createdByEmail, !.state = state]) :
            labels \in SUBSET {"cat::dev", "cat::support"},
            projectPath \in {<<"product">>, <<"haropa", "product">>, <<"rouen">>},
            createdByEmail \in {"true", "false"},
            state \in WorkItemStates}

\* The check the code once had, which compared a line with the one before it only. A run with it must fail.
\* @checking
ValidateNeighbouringMainLabels(lines) ==
    \A lineIndex \in DOMAIN lines : lineIndex > 1 => ~ClashOfLines(lines[lineIndex - 1], lines[lineIndex])

--------------------------------------------------------------------------------
(* The small world: every fault of a configuration, beside sound ones *)

\* Factories without a name, without a zone or sharing one, with lines that stand in them or not.
\* @checking
ConfigurationsOfFactories ==
    LET names == {"Main", "Side", None}
        factories == [name : names, zone : {"A1", "B1", None}, flows : {"right", "down"}]
        factoryNames == names \cup {"Nowhere"}
    IN  {[PlainConfiguration EXCEPT !.oreFactoryName = None, !.factories = triedFactories,
            !.lines = [position \in DOMAIN lineFactoryNames |->
                [TriedLine(position) EXCEPT !.factoryName = lineFactoryNames[position]]]] :
            triedFactories \in UNION {[1..count -> factories] : count \in 0..2},
            lineFactoryNames \in UNION {[1..count -> factoryNames] : count \in 0..2}}

\* Three lines in one or two factories, each feeding any of them, itself, a line that does not exist, or none.
\* @checking
ConfigurationsOfFeeds ==
    {[PlainConfiguration EXCEPT
        !.factories = <<[MainFactory EXCEPT !.flows = flows], SideFactory>>,
        !.oreFactoryName = None,
        !.lines = [position \in 1..3 |-> [TriedLine(position) EXCEPT
            !.feeds = feeds[position], !.factoryName = <<"Main", "Side", factoryName>>[position]]]] :
        feeds \in [1..3 -> {"line1", "line2", "line3", "line4", None}],
        factoryName \in {"Main", "Side"},
        flows \in {"right", "down"}}

\* One line whose steps, exit, storage and parked tank have any labels, the same or none included.
\* @checking
ConfigurationsOfLabelsInLine ==
    LET lists(label, part(_), greatestCount) ==
            UNION {[1..count -> {part(anyLabel) : anyLabel \in {"step::work", label, None}}] : count \in 0..greatestCount}
    IN  {[PlainConfiguration EXCEPT !.lines = <<[TriedLine(1) EXCEPT
            !.steps = steps, !.exits = exits, !.parkedTanks = parkedTanks, !.storage = storage]>>] :
            steps \in lists("step::review", TriedStep, 2),
            exits \in lists("place::exit", TriedPlace, 1),
            parkedTanks \in lists("place::parked", TriedPlace, 1),
            storage \in {None} \cup {TriedStorage(label) : label \in {"step::work", "place::storage", None}}}

\* A line with one thing wrong, or odd and allowed, among those the other sets leave out.
\* @checking
ConfigurationsOfLineAlone ==
    LET line == [TriedLine(1) EXCEPT !.storage = TriedStorage("place::storage")]
        lines ==
            {[line EXCEPT !.key = AllLines],
             [line EXCEPT !.steps[1].name = None],
             [line EXCEPT !.steps[1].placeCount = 0],
             [line EXCEPT !.steps[1].expectedDays = 0],
             [line EXCEPT !.storage.name = None],
             [line EXCEPT !.storage.capacity = 0],
             [line EXCEPT !.storage.capacity = None],
             [line EXCEPT !.exits = <<[TriedPlace("place::exit") EXCEPT !.name = None]>>]}
    IN  {[PlainConfiguration EXCEPT !.lines = <<triedLine>>] : triedLine \in lines}
        \cup {[PlainConfiguration EXCEPT !.lines =
                <<[line EXCEPT !.feeds = "line2", !.shipsBy = "train"], TriedLine(2)>>]}

\* Everything that names a line, a client or a factory, naming one that exists, one that does not, or none.
\* @checking
ConfigurationsOfNames ==
    {[PlainConfiguration EXCEPT
        !.factories = <<[MainFactory EXCEPT !.flows = flows]>>,
        !.lines = <<[TriedLine(1) EXCEPT !.only.client = client, !.shipsBy = shipsBy, !.group = group]>>,
        !.clients = clients,
        !.checks = checks,
        !.oreFactoryName = oreFactoryName] :
        flows \in {"right", "down"},
        client \in {"haropa", "rouen", None},
        shipsBy \in {"train", "rocket", None},
        group \in {"name", None},
        clients \in {TriedClients, <<TriedClients[1]>>, <<>>},
        checks \in {<<>>} \cup {<<[name |-> "name", appliesTo |-> appliesTo, pattern |-> "title"]>> :
            appliesTo \in {AllLines, "line1", "line4"}},
        oreFactoryName \in {"Main", "Nowhere", None}}

\* One or two lines without a main label or sharing one, with every priority.
\* @checking
ConfigurationsOfMainLabels ==
    {[PlainConfiguration EXCEPT
        !.lines = [position \in DOMAIN lines |-> [TriedLine(position) EXCEPT
            !.mainLabel = lines[position].mainLabel, !.only = lines[position].only]],
        !.mainLabelPriority = mainLabelPriority] :
        lines \in ListsOfLines({"cat::dev", "cat::support", None},
                               {Unrestricted, [Unrestricted EXCEPT !.client = "haropa"]}, 2),
        mainLabelPriority \in ListsOfMainLabels({"cat::dev", "cat::support"})}

\* @checking
ConfigurationsOfEarlierVersion ==
    {[PlainConfiguration EXCEPT !.featureSource = featureSource] : featureSource \in {"parent", "label_prefix"}}

\* @checking
ConfigurationsOfEveryFault ==
    ConfigurationsOfFactories \cup ConfigurationsOfFeeds \cup ConfigurationsOfLabelsInLine
        \cup ConfigurationsOfLineAlone \cup ConfigurationsOfNames \cup ConfigurationsOfMainLabels
        \cup ConfigurationsOfEarlierVersion

--------------------------------------------------------------------------------
(* The small world: every place where a work item can be *)

\* Two lines, the first with everything a line can have, feeding the second or not; the ore shown or not.
\* @checking
ConfigurationsOfEveryPlace ==
    LET fullLine == [TriedLine(1) EXCEPT
            !.steps = <<[TriedStep("step::work") EXCEPT !.requires = {"merge_request", "reviewer"}],
                        TriedStep("step::review")>>,
            !.storage = TriedStorage("place::storage"),
            !.parkedTanks = <<TriedPlace("place::parked")>>,
            !.exits = <<TriedPlace("place::exit")>>]
        checks == <<[name |-> "name", appliesTo |-> AllLines, pattern |-> "title"],
                    [name |-> "haropa", appliesTo |-> "line1", pattern |-> "haropa"]>>
    IN  {[PlainConfiguration EXCEPT
            !.lines = <<[fullLine EXCEPT !.feeds = feeds], TriedLine(2)>>,
            !.checks = checks,
            !.oreFactoryName = oreFactoryName] :
            feeds \in {"line2", None}, oreFactoryName \in {"Main", None}}

\* The label is put on the work item at the start of a day.
\* @checking
AddedOnDay(workItemId, label, day) ==
    [workItemId |-> workItemId, label |-> label, action |-> "added", changedAt |-> day * MinutesPerDay]

\* A first work item with any labels of the first line, open or closed, with three histories; a second one with a few labels, to share its places; and a third one, always at the first step, that the second step can block.
\* @checking
WorkItemsOfEveryPlace ==
    LET placeLabels == {"step::work", "step::review", "place::storage", "place::parked", "place::exit"}
        labelSets ==
            {{"cat::dev"} \cup labels : labels \in SUBSET placeLabels}
            \cup {{}, {"step::work"}, {"cat::dev", "cat::support"}, {"cat::support", "step::work"},
                  {"cat::dev", "place::storage", "priority::2"}}
        histories ==
            {{},
             {AddedOnDay(1, "cat::dev", 1), AddedOnDay(1, "step::work", 1), AddedOnDay(1, "step::review", 2)},
             {AddedOnDay(1, "cat::dev", 1), AddedOnDay(1, "cat::support", 2), AddedOnDay(1, "step::work", 3),
              AddedOnDay(1, "step::review", 2)}}
        firstWorkItem(labels, state) ==
            [TriedWorkItem(1) EXCEPT !.labels = labels, !.state = state, !.projectPath = <<"haropa", "product">>,
             !.closedAt = IF state = "closed" THEN 3 * MinutesPerDay ELSE None,
             !.iteration = [startDate |-> 0, dueDate |-> 4]]
        secondWorkItem(labels) == [TriedWorkItem(2) EXCEPT !.labels = labels, !.dueDate = 5]
        mergeRequest == [id |-> 1, workItemId |-> 1, repository |-> "product", state |-> "opened", reviewers |-> {}]
        feature == [id |-> 1, state |-> "opened"]
    IN  {[workItem |-> firstWorkItem(labels, state), labelChanges |-> labelChanges,
          mergeRequests |-> {mergeRequest}, features |-> {feature}] :
            labels \in labelSets, state \in WorkItemStates, labelChanges \in histories}
        \cup {[WithoutHistory(secondWorkItem(labels)) EXCEPT !.features = {feature}] :
            labels \in {{"cat::dev", "step::work"}, {"cat::dev", "step::review"}, {"cat::support", "step::work"},
                        {"cat::dev", "place::storage", "priority::1"}, {"cat::support"}}}
        \cup {WithoutHistory([TriedWorkItem(3) EXCEPT !.labels = {"cat::dev", "step::work"}])}

--------------------------------------------------------------------------------
(* The small world: every way the state changes, in any order *)

\* Two sound configurations, two of an earlier version, and three that a save must refuse.
\* @checking
ConfigurationsOfEveryAction ==
    {PlainConfiguration,
     [PlainConfiguration EXCEPT !.lines = <<TriedLine(1), TriedLine(2)>>, !.mainLabelPriority = <<"cat::support">>],
     [PlainConfiguration EXCEPT !.lines = <<TriedLine(1), TriedLine(1)>>],
     [PlainConfiguration EXCEPT !.factories = <<>>],
     [PlainConfiguration EXCEPT !.lines[1].feeds = "line1"]}
    \cup ConfigurationsOfEarlierVersion

\* Two work items that are read more than once, each time with other values, and share a feature and a merge request.
\* @checking
WorkItemsOfEveryAction ==
    LET mergeRequest(workItemId, state) ==
            [id |-> 1, workItemId |-> workItemId, repository |-> "product", state |-> state, reviewers |-> {}]
        feature(featureId, state) == [id |-> featureId, state |-> state]
        labelled(workItemId, labels) == [TriedWorkItem(workItemId) EXCEPT !.labels = labels]
    IN  {[workItem |-> labelled(1, {"cat::dev", "step::work"}),
          labelChanges |-> {AddedOnDay(1, "step::work", 1)},
          mergeRequests |-> {mergeRequest(1, "opened")},
          features |-> {feature(1, "opened")}],
         [workItem |-> [labelled(1, {"cat::support"}) EXCEPT !.state = "closed", !.closedAt = MinutesPerDay],
          labelChanges |-> {[AddedOnDay(1, "step::work", 2) EXCEPT !.action = "removed"]},
          mergeRequests |-> {},
          features |-> {feature(1, None)}],
         [workItem |-> labelled(2, {"cat::dev", "cat::support"}),
          labelChanges |-> {},
          mergeRequests |-> {mergeRequest(2, "merged")},
          features |-> {feature(1, "opened"), feature(2, None)}],
         WithoutHistory(labelled(2, {})),
         \* What GitLab never says, and the action must refuse: things of another work item, and one thing twice.
         [WithoutHistory(labelled(2, {})) EXCEPT !.labelChanges = {AddedOnDay(1, "step::work", 1)}],
         [WithoutHistory(labelled(2, {})) EXCEPT !.mergeRequests = {mergeRequest(1, "opened")}],
         [WithoutHistory(labelled(2, {})) EXCEPT !.mergeRequests = {mergeRequest(2, "opened"), mergeRequest(2, "merged")}],
         [WithoutHistory(labelled(2, {})) EXCEPT !.features = {feature(1, "opened"), feature(1, "closed")}]}

\* One floor that holds together, and four that do not and must be refused.
\* @checking
FloorsOfEveryAction ==
    LET floor ==
            [workItems |-> {[TriedWorkItem(1) EXCEPT !.labels = {"cat::dev"}]},
             labelChanges |-> {AddedOnDay(1, "cat::dev", 1)},
             mergeRequests |-> {[id |-> 1, workItemId |-> None, repository |-> "product", state |-> "opened",
                                 reviewers |-> {"name"}]},
             features |-> {[id |-> 1, state |-> "opened"]},
             featureMemberships |-> {[workItemId |-> 1, featureId |-> 1]}]
    IN  {floor,
         [floor EXCEPT !.workItems = @ \cup {TriedWorkItem(1)}],
         [floor EXCEPT !.workItems = {}],
         [floor EXCEPT !.features = {}],
         [floor EXCEPT !.mergeRequests = {}, !.labelChanges = {AddedOnDay(2, "cat::dev", 1)}]}

\* @checking
TriedFeatures == [id : {1, 2}, state : {"opened", "closed", None}]

\* @checking
TriedGitlabScopeParts == [kind : {"group", "project"}, path : {<<"haropa">>}]

\* @checking
FirstSyncRun == {[id |-> 1, state |-> "running", startedAt |-> 0]}

\* Two sync runs, the second started when the first was or a day later.
\* @checking
TriedSyncRuns == [id : {1, 2}, state : {"running", "succeeded", "failed"}, startedAt : {0, MinutesPerDay}]

--------------------------------------------------------------------------------
(* The small world: the ways the state changes that a run keeps *)

\* One configuration is put in force, and rewritten when an earlier version wrote it; nothing is read.
\* @checking
SpecOfConfigurations == Init /\ [][ImportFirstConfiguration \/ ConvertEarlierConfiguration]_vars

\* A work item is read that was never read before.
\* @checking
FirstReadingOfWorkItem ==
    LET knownIds == {workItem.id : workItem \in syncedFloor.workItems}
    IN  /\ knownIds # {syncedWorkItem.workItem.id : syncedWorkItem \in SyncedWorkItem}
        /\ SaveSyncedWorkItem
        /\ Cardinality(syncedFloor'.workItems) > Cardinality(knownIds)

\* One configuration is put in force, one sync run starts, and it reads each work item once. Every pair of a tried configuration and tried work items is reached so, in far fewer steps than with every action. What it leaves out is a history that grows over several readings.
\* @checking
SpecOfFirstReadings == Init /\ [][ImportFirstConfiguration \/ StartSyncRun \/ FirstReadingOfWorkItem]_vars

\* Everything computed from the state has a value: TLC writes each out as text, and stops where one has none.
\* @checking
EveryAnswerIsFound ==
    FloorConfigurationIsSound =>
        \A now \in {day * MinutesPerDay : day \in {2, 5, 8}} :
            ToString(<<ServedFloor(now), WhatToReadFromGitlab, SyncStatus>>) # ""
================================================================================
