-------------------------------- MODULE BackEnd --------------------------------
(* The whole back end: the floor configuration, the copy of GitLab and the     *)
(* sync runs, with everything computed from them. How a work item gets its     *)
(* line is taken from LineOfWorkItem.tla, which TLC checks through             *)
(* DetailedFloor.tla; nothing else here is checked by TLC yet.                 *)
EXTENDS PartsOfSyncedFloor, BackEndDeclared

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

--------------------------------------------------------------------------------
(* The checks of the configuration *)

\* The factories without a name or a zone, and those that share one. Each is told by its place in the list. The code takes two names that differ only by capitals for the same; here they are one text.
\* @code backend/crates/config/src/validate_factories.rs::validate_factories
FaultsOfFactories ==
    LET factories == floorConfiguration.factories
    IN  {position \in DOMAIN factories :
            \/ factories[position].name = None
            \/ factories[position].zone = None
            \/ \E earlierPosition \in 1..(position - 1) :
                \/ factories[earlierPosition].name = factories[position].name
                \/ factories[earlierPosition].zone = factories[position].zone}

\* The lines with something wrong in them, without looking at the others, for example no step or no main label.
\* @code backend/crates/config/src/validate_line.rs::validate_line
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
\* @code backend/crates/config/src/validate_line/validate_labels_of_line.rs::label_uses
LabelUses(line) ==
    LET labelsOf(parts) == [position \in DOMAIN parts |-> parts[position].label]
    IN  labelsOf(line.steps)
            \o labelsOf(line.exits)
            \o (IF line.storage = None THEN <<>> ELSE <<line.storage.label>>)
            \o labelsOf(line.parkedTanks)

\* The labels that one line gives to two of its steps, exits, storage and parked tanks. Each comes with the key of the line.
\* @code backend/crates/config/src/validate_line/validate_labels_of_line.rs::validate_labels_of_line
LabelsUsedTwiceInLine ==
    UNION {
        {<<line.key, LabelUses(line)[position]>> : position \in
            {laterPosition \in DOMAIN LabelUses(line) : \E earlierPosition \in 1..(laterPosition - 1) :
                LabelUses(line)[earlierPosition] = LabelUses(line)[laterPosition]}} :
        line \in Members(floorConfiguration.lines)}

\* The keys of the lines from which going to the line fed, and so on, never reaches a line that ends.
\* @code backend/crates/config/src/validate_feeds.rs::feeds_loop
LinesWhoseFeedsLoop ==
    LET lines == Members(floorConfiguration.lines)
        feedOneAnother(lineKeys) == \A line \in lines : line.key \in lineKeys => line.feeds \in lineKeys
    IN  UNION {lineKeys \in SUBSET {line.key : line \in lines} : feedOneAnother(lineKeys)}

\* The lines that feed themselves or a line that does not exist, and the loops of lines feeding one another. Each line is told by its key.
\* @code backend/crates/config/src/validate_feeds.rs::validate_feeds
FaultsOfFeeds ==
    LET lines == Members(floorConfiguration.lines)
        lineKeys == {line.key : line \in lines}
    IN  {line.key : line \in {feedingLine \in lines :
            feedingLine.feeds # None /\ feedingLine.feeds \notin lineKeys}}
        \cup LinesWhoseFeedsLoop

\* The lines in a factory that does not exist, the factories without a line, and the lines feeding a line of another factory.
\* @code backend/crates/config/src/validate_line_factories.rs::validate_line_factories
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
\* @code backend/crates/config/src/validate_clients.rs::validate_line_clients
LinesForUnknownClient ==
    {line \in Members(floorConfiguration.lines) :
        /\ line.only.client # None
        /\ \A client \in Members(floorConfiguration.clients) : client.key # line.only.client}

\* The checks on work items that apply neither to all lines nor to a line that exists.
\* @code backend/crates/config/src/validate_checks.rs::validate_check_scopes
ChecksForUnknownLine ==
    {check \in Members(floorConfiguration.checks) :
        /\ check.appliesTo # AllLines
        /\ \A line \in Members(floorConfiguration.lines) : line.key # check.appliesTo}

\* The lines that are sound but cannot be drawn in a factory whose lines run that way. Lines that run to the right cannot ship by train or be in a group; lines that run up or down cannot feed one another.
\* @code backend/crates/config/src/validate_drawing_limits.rs::validate_drawing_limits
LinesTheFloorCannotDraw ==
    LET lines == Members(floorConfiguration.lines)
        cannotBeDrawnIn(factory, line) ==
            IF factory.flows = "right"
            THEN line.shipsBy = "train" \/ line.group # None
            ELSE \E fedLine \in lines : fedLine.key = line.feeds /\ fedLine.factoryName = factory.name
    IN  {line \in lines : \E factory \in Members(floorConfiguration.factories) :
            factory.name = line.factoryName /\ cannotBeDrawnIn(factory, line)}

\* The factory the ore lies in, none when no ore is shown, or why it cannot lie where the configuration says.
\* @code backend/crates/config/src/validate_ore.rs::validate_ore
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
\* @code backend/crates/config/src/validate_floor_configuration.rs::validate_floor_configuration
FaultsOfFloorConfiguration ==
    LET lines == floorConfiguration.lines
        faultWhen(isWrong, fault) == IF isWrong THEN {<<fault>>} ELSE {}
        faultsAt(kind, places) == {<<kind, place>> : place \in places}
    IN  faultWhen(floorConfiguration.factories = <<>>, "no factory")
        \cup faultWhen(lines = <<>>, "no line")
        \cup faultsAt("factory", FaultsOfFactories)
        \cup faultsAt("line alone", FaultsOfLineAlone)
        \cup faultsAt("label used twice in a line", LabelsUsedTwiceInLine)
        \cup faultWhen(~ValidateMainLabels(lines, EveryPair), "clashing lines")
        \cup faultWhen(~ValidateMainLabelPriority(floorConfiguration.mainLabelPriority, lines), "priority")
        \cup faultsAt("feeds", FaultsOfFeeds)
        \cup faultsAt("lines and factories", FaultsBetweenLinesAndFactories)
        \cup faultsAt("unknown client", LinesForUnknownClient)
        \cup faultsAt("unknown line of a check", ChecksForUnknownLine)
        \cup faultsAt("line that cannot be drawn", LinesTheFloorCannotDraw)
        \cup faultWhen(FactoryOfTheOre.outcome = "err", "ore")

\* There is a configuration in force, and it has no fault.
\* @code backend/crates/api/src/configuration_in_force.rs::current_floor_configuration
FloorConfigurationIsSound == floorConfiguration # None /\ FaultsOfFloorConfiguration = {}

--------------------------------------------------------------------------------
(* Where a work item is *)

\* The path of a group or project contains the other path, on whole names; a path does not contain itself.
\* @code backend/crates/flow/src/path_below.rs::path_below
PathContains(containingPath, path) ==
    /\ Len(containingPath) < Len(path)
    /\ SubSeq(path, 1, Len(containingPath)) = containingPath

\* The first client whose label the work item carries, else the first whose projects contain its project, else none.
\* @code backend/crates/flow/src/client_of.rs::client_of
ClientOf(workItem) ==
    LET clients == floorConfiguration.clients
        labelled == {position \in DOMAIN clients : clients[position].label \in workItem.labels}
        inProject == {position \in DOMAIN clients : \E clientPath \in clients[position].projects :
            clientPath = workItem.projectPath \/ PathContains(clientPath, workItem.projectPath)}
        first(positions) == CHOOSE position \in positions : \A otherPosition \in positions : position <= otherPosition
    IN  CASE labelled # {} -> clients[first(labelled)].key
          [] labelled = {} /\ inProject # {} -> clients[first(inProject)].key
          [] OTHER -> None

\* A work item together with the client it belongs to, as the rules that give it its line look at it.
\* @code backend/crates/flow/src/work_item_with_history.rs::WorkItemWithHistory
WorkItemWithClient(workItem) == workItem @@ [client |-> ClientOf(workItem)]

\* The line that has this key.
\* @checking
LineWithKey(lineKey) == CHOOSE line \in Members(floorConfiguration.lines) : line.key = lineKey

\* When a work item came where a label places it: the last time the label was added, else its creation.
\* @code backend/crates/flow/src/label_added_at.rs::label_added_at
LabelAddedAt(workItem, label) ==
    LET additions == {labelChange \in syncedFloor.labelChanges :
            labelChange.workItemId = workItem.id /\ labelChange.action = "added" /\ labelChange.label = label}
        moments == {labelChange.changedAt : labelChange \in additions}
    IN  IF moments = {}
        THEN workItem.createdAt
        ELSE CHOOSE moment \in moments : \A otherMoment \in moments : otherMoment <= moment

\* The exit, parked tank, step or storage of its line where a work item is, or that it is spilled beside that line, or that no line holds it. An exit wins over a parked tank, which wins over a step, which wins over the storage; of several steps, the one entered last wins.
\* @code backend/crates/flow/src/work_item_position.rs::work_item_position
PositionOfWorkItem(workItem) ==
    LET holding == LineHoldingWorkItem(floorConfiguration, WorkItemWithClient(workItem))
        line == LineWithKey(holding.lineKey)
        carried(parts) == {position \in DOMAIN parts : parts[position].label \in workItem.labels}
        first(positions) == CHOOSE position \in positions : \A otherPosition \in positions : position <= otherPosition
        enteredAt(stepPosition) == LabelAddedAt(workItem, line.steps[stepPosition].label)
        enteredLast(stepPositions) == CHOOSE position \in stepPositions : \A otherPosition \in stepPositions :
            \/ enteredAt(otherPosition) < enteredAt(position)
            \/ enteredAt(otherPosition) = enteredAt(position) /\ otherPosition <= position
    IN  IF holding.outcome = "err"
            THEN [kind |-> "on_no_line", noLineReason |-> holding.noLineReason]
        ELSE IF carried(line.exits) # {}
            THEN [kind |-> "in_exit", lineKey |-> line.key, exit |-> first(carried(line.exits))]
        ELSE IF carried(line.parkedTanks) # {}
            THEN [kind |-> "parked", lineKey |-> line.key, parkedTank |-> first(carried(line.parkedTanks))]
        ELSE IF carried(line.steps) # {}
            THEN [kind |-> "at_step", lineKey |-> line.key, step |-> enteredLast(carried(line.steps)),
                  enteredAt |-> enteredAt(enteredLast(carried(line.steps)))]
        ELSE IF line.storage # None /\ line.storage.label \in workItem.labels
            THEN [kind |-> "in_storage", lineKey |-> line.key,
                  enteredAt |-> LabelAddedAt(workItem, line.storage.label)]
        ELSE [kind |-> "spilled", lineKey |-> line.key]

\* The work items that are not closed.
\* @code backend/crates/flow/src/positioned_work_item.rs::open_work_item_position
OpenWorkItems == {workItem \in syncedFloor.workItems : IsOpen(workItem)}

\* The line whose end a closed work item left by, or none when it was not released.
\* @code backend/crates/flow/src/released.rs::released_from_line
LineThatReleasedWorkItem(workItem) ==
    LET lineKey == LineAClosedWorkItemWasOn(floorConfiguration, syncedFloor, workItem)
    IN  IF ~IsOpen(workItem) /\ lineKey # None /\ LineWithKey(lineKey).feeds = None THEN lineKey ELSE None

--------------------------------------------------------------------------------
(* The stations; a step is told by the key of its line and its place in it *)

\* The step after a given one, on the same line or at the start of the line it feeds, or none.
\* @code backend/crates/flow/src/next_step.rs::next_step
NextStep(stepAddress) ==
    LET line == LineWithKey(stepAddress.lineKey)
    IN  IF stepAddress.step < Len(line.steps)
            THEN [lineKey |-> line.key, step |-> stepAddress.step + 1]
        ELSE IF line.feeds # None /\ LineWithKey(line.feeds).steps # <<>>
            THEN [lineKey |-> line.feeds, step |-> 1]
        ELSE None

\* The open work items at a step, in work or waiting.
\* @code backend/crates/flow/src/line_floor/work_item_at_step.rs::work_items_at_step
WorkItemsAtStep(stepAddress) ==
    {workItem \in OpenWorkItems :
        LET position == PositionOfWorkItem(workItem)
        IN  /\ position.kind = "at_step"
            /\ position.lineKey = stepAddress.lineKey
            /\ position.step = stepAddress.step}

\* At each station, the work items that entered first are in work, as many as it has places, and the others wait.
\* @code backend/crates/flow/src/line_floor/work_item_place.rs::work_items_with_place
WorkItemsInWorkOrWaiting(stepAddress) ==
    LET workItems == WorkItemsAtStep(stepAddress)
        placeCount == LineWithKey(stepAddress.lineKey).steps[stepAddress.step].placeCount
        enteredAt(workItem) == PositionOfWorkItem(workItem).enteredAt
        enteredBefore(workItem) == {otherWorkItem \in workItems :
            \/ enteredAt(otherWorkItem) < enteredAt(workItem)
            \/ enteredAt(otherWorkItem) = enteredAt(workItem) /\ otherWorkItem.id < workItem.id}
        inWork == {workItem \in workItems : Cardinality(enteredBefore(workItem)) < placeCount}
    IN  [inWork |-> inWork, waiting |-> workItems \ inWork]

\* Work items wait at a station, and at least as many as it has places.
\* @code backend/crates/flow/src/line_floor/station_load.rs::is_bottleneck
IsBottleneck(stepAddress) ==
    LET waitingCount == Cardinality(WorkItemsInWorkOrWaiting(stepAddress).waiting)
    IN  /\ waitingCount > 0
        /\ waitingCount >= LineWithKey(stepAddress.lineKey).steps[stepAddress.step].placeCount

\* Whether a station is running, a bottleneck, blocked, starved or idle.
\* @code backend/crates/flow/src/line_floor/station_state.rs::station_state
StateOfStation(stepAddress) ==
    LET isEmpty == WorkItemsAtStep(stepAddress) = {}
        nextStep == NextStep(stepAddress)
        isStoredBeforeIt(workItem) ==
            LET position == PositionOfWorkItem(workItem)
            IN  position.kind = "in_storage" /\ position.lineKey = stepAddress.lineKey
        someAreStoredBeforeIt == stepAddress.step = 1 /\ \E workItem \in OpenWorkItems : isStoredBeforeIt(workItem)
    IN  IF IsBottleneck(stepAddress) THEN "bottleneck"
        ELSE IF ~isEmpty /\ nextStep # None /\ IsBottleneck(nextStep) THEN "blocked"
        ELSE IF isEmpty /\ someAreStoredBeforeIt THEN "idle"
        ELSE IF isEmpty THEN "starved"
        ELSE "running"

\* How long a work item has been at its step, against the days expected there. It is asked only of a work item at a step.
\* @code backend/crates/flow/src/line_floor/work_item_age.rs::WorkItemAge
AgeOfWorkItem(workItem, now) ==
    LET position == PositionOfWorkItem(workItem)
    IN  [daysInStep |-> WorkingDaysBetween(position.enteredAt, now),
         expectedDays |-> LineWithKey(position.lineKey).steps[position.step].expectedDays]

--------------------------------------------------------------------------------
(* The ore and the floor that is served *)

\* The name of the patch a work item lies in: the subgroup or project directly inside the deepest group read that contains its project, or the whole path when none does.
\* @code backend/crates/flow/src/ore_patches.rs::patch_name
NameOfPatch(workItem) ==
    LET path == workItem.projectPath
        depths == {Len(groupPath) : groupPath \in
            {anyPath \in Members(floorConfiguration.gitlab.groups) : PathContains(anyPath, path)}}
        greatestDepth == CHOOSE depth \in depths : \A otherDepth \in depths : otherDepth <= depth
    IN  IF depths = {} THEN path ELSE <<path[greatestDepth + 1]>>

\* The open work items no line holds, each with the reason, grouped by where their projects are. There is none when no ore is shown.
\* @code backend/crates/flow/src/ore_patches.rs::ore_patches
\* @code backend/crates/flow/src/ore_patches/ore_work_item.rs::ore_work_item
OrePatches ==
    LET ore == {workItem \in syncedFloor.workItems : IsOre(floorConfiguration, WorkItemWithClient(workItem))}
        oreWorkItem(workItem) ==
            [workItem |-> workItem,
             noLineReason |-> NoLineReason(floorConfiguration, WorkItemWithClient(workItem))]
        patch(patchName) ==
            [name |-> patchName,
             oreWorkItems |-> {oreWorkItem(workItem) : workItem \in
                {anyWorkItem \in ore : NameOfPatch(anyWorkItem) = patchName}}]
    IN  IF floorConfiguration.oreFactoryName = None
        THEN {}
        ELSE {patch(patchName) : patchName \in {NameOfPatch(workItem) : workItem \in ore}}

\* The floor the page is given at this moment, or none while the configuration in force has a fault.
\* @code backend/crates/api/src/route/floor.rs::floor
ServedFloor(now) ==
    IF FloorConfigurationIsSound THEN FloorSnapshot(floorConfiguration, syncedFloor, now) ELSE None

--------------------------------------------------------------------------------
(* The copying from GitLab *)

\* For each group and project of the configuration, from when its changes are read: shortly before its last reading, or from the beginning. Shortly is ten minutes; none stands for the beginning.
\* @code backend/crates/sync/src/run_sync.rs::issues_to_read
\* @code backend/crates/sync/src/run_sync.rs::OVERLAP_MINUTES
WhatToReadFromGitlab ==
    LET scope == floorConfiguration.gitlab
        gitlabScopeParts == {[kind |-> "group", path |-> path] : path \in Members(scope.groups)}
            \cup {[kind |-> "project", path |-> path] : path \in Members(scope.projects)}
        readings(gitlabScopePart) ==
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart = gitlabScopePart}
        changedSince(gitlabScopePart) ==
            IF readings(gitlabScopePart) = {}
            THEN None
            ELSE (CHOOSE reading \in readings(gitlabScopePart) : TRUE).lastReadAt - 10
    IN  {[gitlabScopePart |-> gitlabScopePart, changedSince |-> changedSince(gitlabScopePart)] :
            gitlabScopePart \in gitlabScopeParts}

\* The latest sync run and the last one that succeeded. Each is none when there is no such run.
\* @code backend/crates/api/src/route/sync_status.rs::sync_status
SyncStatus ==
    LET latestOf(runs) == IF runs = {} THEN None ELSE
            CHOOSE syncRun \in runs : \A otherSyncRun \in runs : otherSyncRun.id <= syncRun.id
    IN  [latestSyncRun |-> latestOf(syncRuns),
         lastSucceededSyncRun |-> latestOf({syncRun \in syncRuns : syncRun.state = "succeeded"})]

\* The sync runs that have not ended.
\* @code backend/crates/domain/src/sync_run.rs::SyncState
RunningSyncRuns == {syncRun \in syncRuns : syncRun.state = "running"}

\* No two of these things have the same id.
\* @checking
HaveDifferentIds(things) == \A thing, otherThing \in things : thing.id = otherThing.id => thing = otherThing

\* Every work item and feature that the copy names is in the copy.
\* @checking
PointsOnlyWithinItself(someFloor) ==
    LET workItemIds == {workItem.id : workItem \in someFloor.workItems}
        featureIds == {feature.id : feature \in someFloor.features}
    IN  /\ \A labelChange \in someFloor.labelChanges : labelChange.workItemId \in workItemIds
        /\ \A mergeRequest \in someFloor.mergeRequests : mergeRequest.workItemId \in workItemIds \cup {None}
        /\ \A featureMembership \in someFloor.featureMemberships :
            featureMembership.workItemId \in workItemIds /\ featureMembership.featureId \in featureIds

\* The merge requests kept once these are saved: one known already is replaced.
\* @code backend/crates/store/src/merge_request.rs::upsert
MergeRequestsOnceSaved(readMergeRequests) ==
    {mergeRequest \in syncedFloor.mergeRequests :
        \A readMergeRequest \in readMergeRequests : readMergeRequest.id # mergeRequest.id}
    \cup readMergeRequests

\* The features kept once these are saved: one read without a state keeps the state it had.
\* @code backend/crates/store/src/feature.rs::upsert
FeaturesOnceSaved(readFeatures) ==
    LET known(readFeature) == {feature \in syncedFloor.features : feature.id = readFeature.id}
        savedFeature(readFeature) ==
            IF readFeature.state = None /\ known(readFeature) # {}
            THEN CHOOSE feature \in known(readFeature) : TRUE
            ELSE readFeature
    IN  {feature \in syncedFloor.features : \A readFeature \in readFeatures : readFeature.id # feature.id}
        \cup {savedFeature(readFeature) : readFeature \in readFeatures}

--------------------------------------------------------------------------------
(* The ways the state changes *)

\* Nothing was ever saved, read or started.
Init ==
    /\ floorConfiguration = None
    /\ syncedFloor = [workItems |-> {}, labelChanges |-> {}, mergeRequests |-> {}, features |-> {},
                      featureMemberships |-> {}]
    /\ lastReadingsOfGitlab = {}
    /\ syncRuns = {}

\* At its start, the program saves the configuration written in the file `factory.yaml`. No configuration was ever saved, and the one in the file passes every check.
\* @code backend/crates/api/src/stored_or_imported_configuration.rs::imported_configuration
ImportFirstConfiguration ==
    /\ floorConfiguration = None
    /\ floorConfiguration' \in FloorConfiguration
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedFloor, lastReadingsOfGitlab, syncRuns>>

\* At its start, the program puts in force the newest configuration rewritten the way this version writes it, and saves it when it has no fault. The newest configuration was written by an earlier version of the program.
\* @code backend/crates/api/src/stored_or_imported_configuration.rs::configuration_of_this_version
ConvertEarlierConfiguration ==
    /\ floorConfiguration # None
    /\ ConvertedToThisVersion(floorConfiguration) # floorConfiguration
    /\ floorConfiguration' = ConvertedToThisVersion(floorConfiguration)
    /\ floorConfiguration' \in FloorConfiguration
    /\ UNCHANGED <<syncedFloor, lastReadingsOfGitlab, syncRuns>>

\* The owner replaces the floor configuration. Every check of the configuration passes.
\* @code backend/crates/api/src/route/save_floor_configuration.rs::save_floor_configuration
SaveConfiguration ==
    /\ floorConfiguration # None
    /\ floorConfiguration' \in FloorConfiguration
    /\ FaultsOfFloorConfiguration' = {}
    /\ UNCHANGED <<syncedFloor, lastReadingsOfGitlab, syncRuns>>

\* The program at its start, or the owner with the sync button, starts copying from GitLab. No sync run is running, the address and the token of GitLab are set, and the configuration in force has no fault.
\* @code backend/crates/api/src/route/start_sync.rs::start_sync
\* @code backend/crates/api/src/sync_in_background.rs::sync_in_background
\* @code backend/crates/store/src/sync_run.rs::start
StartSyncRun ==
    /\ RunningSyncRuns = {}
    /\ GitlabIsConfigured
    /\ FloorConfigurationIsSound
    /\ \E newSyncRun \in SyncRun :
        /\ newSyncRun.state = "running"
        /\ \A syncRun \in syncRuns : syncRun.id < newSyncRun.id /\ syncRun.startedAt <= newSyncRun.startedAt
        /\ syncRuns' = syncRuns \cup {newSyncRun}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, lastReadingsOfGitlab>>

\* The running sync run replaces one work item and its features by what GitLab says now, adds its new label changes, and adds or replaces its merge requests. A sync run is running and has read the work item from GitLab.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
\* @code backend/crates/store/src/synced_work_item.rs::save
SaveSyncedWorkItem ==
    /\ RunningSyncRuns # {}
    /\ \E workItem \in WorkItem, readFeatures \in SUBSET Feature :
        \E readLabelChanges \in SUBSET {labelChange \in LabelChange : labelChange.workItemId = workItem.id},
           readMergeRequests \in SUBSET {mergeRequest \in MergeRequest : mergeRequest.workItemId = workItem.id} :
            /\ HaveDifferentIds(readFeatures)
            /\ HaveDifferentIds(readMergeRequests)
            /\ syncedFloor' =
                    [workItems |-> {known \in syncedFloor.workItems : known.id # workItem.id} \cup {workItem},
                     labelChanges |-> syncedFloor.labelChanges \cup readLabelChanges,
                     mergeRequests |-> MergeRequestsOnceSaved(readMergeRequests),
                     features |-> FeaturesOnceSaved(readFeatures),
                     featureMemberships |->
                        {known \in syncedFloor.featureMemberships : known.workItemId # workItem.id}
                        \cup {[workItemId |-> workItem.id, featureId |-> feature.id] : feature \in readFeatures}]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes which features are open and closes all the others. A sync run is running, has saved every work item it read, and could ask GitLab for the list of open features.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
\* @code backend/crates/store/src/feature.rs::save_open
SaveOpenFeatures ==
    /\ RunningSyncRuns # {}
    /\ \E openFeatures \in SUBSET {feature \in Feature : feature.state = "opened"} :
        syncedFloor' = [syncedFloor EXCEPT !.features =
            openFeatures \cup {[known EXCEPT !.state = "closed"] : known \in
                {feature \in syncedFloor.features :
                    \A openFeature \in openFeatures : openFeature.id # feature.id}}]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The running sync run notes, for one group or project, that it was read up to the start of the run. A sync run is running and has saved everything it read.
\* @code backend/crates/sync/src/run_sync.rs::read_and_save
\* @code backend/crates/store/src/gitlab_scope_part.rs::save_last_read_at
NoteReadingOfGitlab ==
    /\ \E syncRun \in RunningSyncRuns, readPart \in GitlabScopePart :
        lastReadingsOfGitlab' =
            {reading \in lastReadingsOfGitlab : reading.gitlabScopePart # readPart}
            \cup {[gitlabScopePart |-> readPart, lastReadAt |-> syncRun.startedAt]}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, syncRuns>>

\* The running sync run becomes succeeded, with what it counted, or failed, with the reason. A sync run is running and has saved everything, or could not go on.
\* @code backend/crates/sync/src/run_sync.rs::run_sync
\* @code backend/crates/store/src/sync_run.rs::finish_succeeded
\* @code backend/crates/store/src/sync_run.rs::finish_failed
EndSyncRun ==
    /\ \E syncRun \in RunningSyncRuns, endState \in {"succeeded", "failed"} :
        syncRuns' = (syncRuns \ {syncRun}) \cup {[syncRun EXCEPT !.state = endState]}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, lastReadingsOfGitlab>>

\* At its start, the program marks as failed any sync run still noted as running, since it stopped with the program.
\* @code backend/crates/store/src/sync_run.rs::fail_interrupted
FailInterruptedSyncRuns ==
    /\ RunningSyncRuns # {}
    /\ syncRuns' = (syncRuns \ RunningSyncRuns)
            \cup {[syncRun EXCEPT !.state = "failed"] : syncRun \in RunningSyncRuns}
    /\ UNCHANGED <<floorConfiguration, syncedFloor, lastReadingsOfGitlab>>

\* At its start, when asked to, the program saves made-up work items to show the floor without GitLab. No work item is stored, and the configuration in force has no fault.
\* @code backend/crates/api/src/seed_sample_work_items.rs::seed_sample_work_items
FillWithSampleWorkItems ==
    /\ syncedFloor.workItems = {}
    /\ FloorConfigurationIsSound
    /\ \E sampleFloor \in SyncedFloor :
        /\ HaveDifferentIds(sampleFloor.workItems)
        /\ HaveDifferentIds(sampleFloor.mergeRequests)
        /\ HaveDifferentIds(sampleFloor.features)
        /\ PointsOnlyWithinItself(sampleFloor)
        /\ syncedFloor' =
                [workItems |-> sampleFloor.workItems,
                 labelChanges |-> syncedFloor.labelChanges \cup sampleFloor.labelChanges,
                 mergeRequests |-> MergeRequestsOnceSaved(sampleFloor.mergeRequests),
                 features |-> FeaturesOnceSaved(sampleFloor.features),
                 featureMemberships |-> syncedFloor.featureMemberships \cup sampleFloor.featureMemberships]
    /\ UNCHANGED <<floorConfiguration, lastReadingsOfGitlab, syncRuns>>

\* The only ways the state changes.
Next ==
    \/ ImportFirstConfiguration
    \/ ConvertEarlierConfiguration
    \/ SaveConfiguration
    \/ StartSyncRun
    \/ SaveSyncedWorkItem
    \/ SaveOpenFeatures
    \/ NoteReadingOfGitlab
    \/ EndSyncRun
    \/ FailInterruptedSyncRuns
    \/ FillWithSampleWorkItems

Spec == Init /\ [][Next]_vars

--------------------------------------------------------------------------------
(* What must always be true of the configuration, as long as it has no fault: *)
(* a faulty one gives no floor                                                 *)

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

\* While the configuration in force has a fault, no floor is served.
\* @invariant
\* @test backend/crates/api/src/configuration_in_force.rs::a_faulty_configuration_gives_no_floor_configuration
NoFloorFromFaultyConfiguration ==
    (floorConfiguration # None /\ FaultsOfFloorConfiguration # {}) => \A now \in Nat : ServedFloor(now) = None

\* No two factories have the same name or stand in the same zone.
\* @invariant
\* @test backend/crates/config/tests/invariants/factories_told_apart.rs::no_two_factories_have_the_same_name_or_zone
FactoriesToldApart ==
    FloorConfigurationIsSound =>
        \A position, otherPosition \in DOMAIN floorConfiguration.factories :
            position # otherPosition =>
                /\ floorConfiguration.factories[position].name # floorConfiguration.factories[otherPosition].name
                /\ floorConfiguration.factories[position].zone # floorConfiguration.factories[otherPosition].zone

\* Every line stands in a factory that exists, and every factory has a line.
\* @invariant
\* @test backend/crates/config/tests/invariants/lines_and_factories_match.rs::every_line_stands_in_a_factory_that_exists_and_every_factory_has_a_line
LinesAndFactoriesMatch ==
    FloorConfigurationIsSound =>
        {line.factoryName : line \in Members(floorConfiguration.lines)}
            = {factory.name : factory \in Members(floorConfiguration.factories)}

\* Every line has a main label, which is not blank.
\* @invariant
\* @test backend/crates/config/tests/invariants/every_line_has_a_main_label.rs::every_line_has_a_main_label_which_is_not_blank
EveryLineHasMainLabel ==
    FloorConfigurationIsSound => \A line \in Members(floorConfiguration.lines) : line.mainLabel # None

\* Within one line, a label belongs to one step, exit, storage or parked tank only.
\* @invariant
\* @test backend/crates/config/tests/invariants/one_place_per_label_in_a_line.rs::within_a_line_a_label_belongs_to_one_place_only
OnePlacePerLabelInLine ==
    FloorConfigurationIsSound =>
        \A line \in Members(floorConfiguration.lines) :
            Cardinality(Members(LabelUses(line))) = Len(LabelUses(line))

\* Every label in the priority list is the main label of a line and is listed once.
\* @invariant
\* @test backend/crates/flow/tests/invariants/priority_lists_main_labels_once.rs::the_priority_lists_only_main_labels_of_lines_each_once
PriorityListsMainLabelsOnce ==
    FloorConfigurationIsSound =>
        /\ Members(floorConfiguration.mainLabelPriority)
            \subseteq {line.mainLabel : line \in Members(floorConfiguration.lines)}
        /\ Cardinality(Members(floorConfiguration.mainLabelPriority)) = Len(floorConfiguration.mainLabelPriority)

\* Going from a line to the one it feeds, and so on, always reaches a line that ends.
\* @invariant
\* @test backend/crates/flow/tests/invariants/feeds_never_loops.rs::following_feeds_from_line_to_line_never_loops
FeedsNeverLoops == FloorConfigurationIsSound => LinesWhoseFeedsLoop = {}

\* A line that feeds another names one that exists.
\* @invariant
\* @test backend/crates/flow/tests/invariants/feeds_name_existing_lines.rs::a_line_that_feeds_another_names_one_that_exists
FeedsNameExistingLines ==
    FloorConfigurationIsSound =>
        {line.feeds : line \in Members(floorConfiguration.lines)}
            \subseteq {line.key : line \in Members(floorConfiguration.lines)} \cup {None}

\* A line feeds only a line of its own factory.
\* @invariant
\* @test backend/crates/flow/tests/invariants/feeds_stays_in_one_factory.rs::a_line_feeds_only_a_line_of_its_own_factory
FeedsStaysInOneFactory ==
    FloorConfigurationIsSound =>
        \A line \in Members(floorConfiguration.lines) :
            line.feeds # None => LineWithKey(line.feeds).factoryName = line.factoryName

\* A line restricted to a client names one that the configuration lists.
\* @invariant
\* @test backend/crates/config/tests/invariants/restrictions_name_listed_clients.rs::a_line_restricted_to_a_client_names_one_that_is_listed
RestrictionsNameListedClients ==
    FloorConfigurationIsSound =>
        {line.only.client : line \in Members(floorConfiguration.lines)}
            \subseteq {client.key : client \in Members(floorConfiguration.clients)} \cup {None}

\* A check on work items applies to all lines or to one that exists.
\* @invariant
\* @test backend/crates/config/tests/invariants/checks_apply_to_existing_lines.rs::a_check_applies_to_all_lines_or_to_one_that_exists
ChecksApplyToExistingLines ==
    FloorConfigurationIsSound =>
        {check.appliesTo : check \in Members(floorConfiguration.checks)}
            \subseteq {line.key : line \in Members(floorConfiguration.lines)} \cup {AllLines}

\* The ore, when it is shown, lies in a factory that exists.
\* @invariant
\* @test backend/crates/config/tests/invariants/ore_lies_in_existing_factory.rs::the_ore_lies_in_a_factory_that_exists
OreLiesInExistingFactory ==
    FloorConfigurationIsSound =>
        \/ floorConfiguration.oreFactoryName = None
        \/ \E factory \in Members(floorConfiguration.factories) :
            factory.name = floorConfiguration.oreFactoryName

--------------------------------------------------------------------------------
(* What must always be true of the copy of GitLab as it is kept, between two *)
(* saves of a sync run too                                                   *)

\* Every label change kept is one of a work item that is kept.
\* @invariant
\* @test backend/crates/api/tests/invariants/label_changes_point_to_synced_work_items.rs::every_label_change_kept_is_of_a_work_item_that_is_kept
LabelChangesPointToSyncedWorkItems ==
    {labelChange.workItemId : labelChange \in syncedFloor.labelChanges}
        \subseteq {workItem.id : workItem \in syncedFloor.workItems}

\* Every merge request kept is linked to a work item that is kept, or to none.
\* @invariant
\* @test backend/crates/api/tests/invariants/merge_requests_point_to_synced_work_items.rs::every_merge_request_kept_is_linked_to_a_work_item_that_is_kept_or_to_none
MergeRequestsPointToSyncedWorkItems ==
    {mergeRequest.workItemId : mergeRequest \in syncedFloor.mergeRequests}
        \subseteq {workItem.id : workItem \in syncedFloor.workItems} \cup {None}

\* Every feature membership kept is one of a work item that is kept.
\* @invariant
\* @test backend/crates/api/tests/invariants/feature_memberships_point_to_synced_work_items.rs::every_feature_membership_kept_is_of_a_work_item_that_is_kept
FeatureMembershipsPointToSyncedWorkItems ==
    {featureMembership.workItemId : featureMembership \in syncedFloor.featureMemberships}
        \subseteq {workItem.id : workItem \in syncedFloor.workItems}

\* Every feature membership kept is one in a feature that is kept.
\* @invariant
\* @test backend/crates/api/tests/invariants/feature_memberships_point_to_synced_features.rs::every_feature_membership_kept_is_in_a_feature_that_is_kept
FeatureMembershipsPointToSyncedFeatures ==
    {featureMembership.featureId : featureMembership \in syncedFloor.featureMemberships}
        \subseteq {feature.id : feature \in syncedFloor.features}

--------------------------------------------------------------------------------
(* What must always be true of the floor *)

\* A work item is held by at most one line.
\* @invariant
\* @test backend/crates/flow/tests/invariants/at_most_one_line.rs::a_work_item_is_held_by_at_most_one_line
AtMostOneLine ==
    FloorConfigurationIsSound =>
        \A workItem \in syncedFloor.workItems :
            IsTakenByAtMostOneLine(floorConfiguration, WorkItemWithClient(workItem))

\* The line shown to hold a work item is the one that takes it by its main label and restriction, and none is shown when none takes it.
\* @invariant
\* @test backend/crates/flow/tests/invariants/held_by_the_line_that_takes_it.rs::a_work_item_is_held_by_the_line_that_takes_it
HoldingLineTakesWorkItem ==
    FloorConfigurationIsSound =>
        \A workItem \in syncedFloor.workItems :
            IsHeldByLineTakingIt(floorConfiguration, WorkItemWithClient(workItem))

\* When the ore is shown, an open work item is seen in exactly one place: at a place of its line, spilled beside it, or in the ore.
\* @invariant
\* @test backend/crates/flow/tests/invariants/exactly_one_place.rs::an_open_work_item_is_in_exactly_one_place
ExactlyOnePlace ==
    (FloorConfigurationIsSound /\ floorConfiguration.oreFactoryName # None) =>
        \A workItem \in OpenWorkItems :
            LET placesOnLine == {position \in {PositionOfWorkItem(workItem)} : position.kind # "on_no_line"}
                patchesHoldingIt == {patch \in OrePatches :
                    \E oreWorkItem \in patch.oreWorkItems : oreWorkItem.workItem = workItem}
            IN  Cardinality(placesOnLine) + Cardinality(patchesHoldingIt) = 1

\* Every work item in the ore says why no line holds it.
\* @invariant
\* @test backend/crates/flow/tests/invariants/ore_has_a_reason.rs::a_work_item_in_the_ore_says_why_no_line_holds_it
OreHasReason ==
    FloorConfigurationIsSound =>
        \A patch \in OrePatches : \A oreWorkItem \in patch.oreWorkItems :
            oreWorkItem.noLineReason.kind \in
                {"no_main_label", "main_labels_without_priority", "not_taken_by_lines_of_main_label"}

\* At most one sync run is running.
\* @invariant
\* @test backend/crates/api/tests/postgres_integration.rs::only_one_sync_run_runs_at_a_time
AtMostOneSyncRunRunning == Cardinality(RunningSyncRuns) <= 1
================================================================================
