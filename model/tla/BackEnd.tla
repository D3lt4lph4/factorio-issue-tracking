-------------------------------- MODULE BackEnd --------------------------------
(* The whole back end: the floor configuration, the copy of GitLab and the     *)
(* sync runs, with everything computed from them, every way they change and    *)
(* what must always be true. TLC checks it: each BackEnd_*.cfg is one run, on  *)
(* a small world told in the last section, which is only there for that.       *)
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
        \cup faultWhen(~ValidateMainLabels(lines), "clashing lines")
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

\* The line a work item was on when it was closed, told by its labels or, when they were removed, by its label changes. The label changes are looked at when it carries no main label any more: the one it received last counts. It is none when the work item never was at a step of that line, or left it through an exit.
\* @code backend/crates/flow/src/line_that_held_closed_work_item.rs::line_that_held_closed_work_item
LineAClosedWorkItemWasOn(workItem) ==
    LET lines == Members(floorConfiguration.lines)
        additions == {labelChange \in syncedFloor.labelChanges :
            labelChange.workItemId = workItem.id /\ labelChange.action = "added"}
        additionsOfMainLabels == {addition \in additions : \E line \in lines : line.mainLabel = addition.label}
        lastAddition == CHOOSE addition \in additionsOfMainLabels :
            \A otherAddition \in additionsOfMainLabels : otherAddition.changedAt <= addition.changedAt
        carriesNoMainLabel(holding) ==
            holding.outcome = "err" /\ holding.noLineReason.kind = "no_main_label"
        holdingByItsLabels == LineHoldingWorkItem(floorConfiguration, WorkItemWithClient(workItem))
        lastHolding ==
            IF carriesNoMainLabel(holdingByItsLabels) /\ additionsOfMainLabels # {}
            THEN LineOfMainLabelTaking(floorConfiguration, lastAddition.label, WorkItemWithClient(workItem))
            ELSE holdingByItsLabels
        lastLine == LineWithKey(lastHolding.lineKey)
        leftThroughAnExit == \E exit \in Members(lastLine.exits) : exit.label \in workItem.labels
        wasAtAStep == \E step \in Members(lastLine.steps) :
            step.label \in workItem.labels \/ \E addition \in additions : addition.label = step.label
    IN  IF lastHolding.outcome = "ok" /\ ~leftThroughAnExit /\ wasAtAStep THEN lastLine.key ELSE None

\* The line whose end a closed work item left by, or none when it was not released.
\* @code backend/crates/flow/src/released.rs::released_from_line
LineThatReleasedWorkItem(workItem) ==
    LET lineKey == LineAClosedWorkItemWasOn(workItem)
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

\* A day has 1440 minutes.
\* @checking
MinutesPerDay == 24 * 60

\* The working time between two moments, weekends left out, zero when the second is not after the first. It is in minutes here, where the code counts days and parts of a day.
\* @code backend/crates/flow/src/working_days.rs::working_days_between
WorkingMinutesBetween(from, to) ==
    LET workingMinutesBefore(moment) ==
            LET day == moment \div MinutesPerDay
                dayOfWeek == day % 7
            IN  (day \div 7) * 5 * MinutesPerDay
                    + (IF dayOfWeek < 5
                       THEN dayOfWeek * MinutesPerDay + (moment % MinutesPerDay)
                       ELSE 5 * MinutesPerDay)
    IN  IF to <= from THEN 0 ELSE workingMinutesBefore(to) - workingMinutesBefore(from)

\* How long a work item has been at its step, against the days expected there. It is asked only of a work item at a step.
\* @code backend/crates/flow/src/line_floor/work_item_age.rs::WorkItemAge
AgeOfWorkItem(workItem, now) ==
    LET position == PositionOfWorkItem(workItem)
    IN  [minutesInStep |-> WorkingMinutesBetween(position.enteredAt, now),
         expectedDays |-> LineWithKey(position.lineKey).steps[position.step].expectedDays]

RECURSIVE ExpectedDaysAfterStep(_)

\* The days expected at all the steps after a given one, along the lines fed, until a line that ends. It is asked only of a configuration without a fault, whose feeds never loop.
\* @code backend/crates/flow/src/line_floor/work_item_deadline_status.rs::expected_days_ahead
ExpectedDaysAfterStep(stepAddress) ==
    LET nextStep == NextStep(stepAddress)
    IN  IF nextStep = None
        THEN 0
        ELSE LineWithKey(nextStep.lineKey).steps[nextStep.step].expectedDays + ExpectedDaysAfterStep(nextStep)

\* Whether a work item will make its deadline, by the days expected at the steps ahead of it. The deadline is its due date or else the end of its iteration: it is late once that day is over, at risk when less working time remains than is expected, on track otherwise. It is asked only of a work item at a step.
\* @code backend/crates/flow/src/line_floor/work_item_deadline_status.rs::work_item_deadline_status
DeadlineStatusOfWorkItem(workItem, now) ==
    LET deadline ==
            IF workItem.dueDate # None THEN workItem.dueDate
            ELSE IF workItem.iteration # None THEN workItem.iteration.dueDate
            ELSE None
        endOfDeadline == (deadline + 1) * MinutesPerDay
        position == PositionOfWorkItem(workItem)
        age == AgeOfWorkItem(workItem, now)
        minutesLeftAtItsStep ==
            IF age.minutesInStep < age.expectedDays * MinutesPerDay
            THEN age.expectedDays * MinutesPerDay - age.minutesInStep
            ELSE 0
        minutesAhead == minutesLeftAtItsStep
            + ExpectedDaysAfterStep([lineKey |-> position.lineKey, step |-> position.step]) * MinutesPerDay
    IN  IF deadline = None THEN "no_deadline"
        ELSE IF now >= endOfDeadline THEN "late"
        ELSE IF WorkingMinutesBetween(now, endOfDeadline) < minutesAhead THEN "at_risk"
        ELSE "on_track"

\* The names of the checks of a line that a work item fails: the pattern is neither in its title nor in its description.
\* @code backend/crates/flow/src/line_floor/work_item_warnings.rs::failed_check_warnings
NamesOfFailedChecks(lineKey, workItem) ==
    {check.name : check \in {anyCheck \in Members(floorConfiguration.checks) :
        /\ anyCheck.appliesTo \in {AllLines, lineKey}
        /\ ~PatternIsFoundIn(anyCheck.pattern, workItem.title)
        /\ workItem.description # None => ~PatternIsFoundIn(anyCheck.pattern, workItem.description)}}

\* What a work item at a step lacks or breaks, for example a merge request the step requires. It can also carry the labels of several steps, fail a check, have a merge request without the reviewer the step requires, or have no due date. A merge request that was closed counts for nothing.
\* @code backend/crates/flow/src/line_floor/work_item_warnings.rs::work_item_warnings
WarningsOfWorkItem(workItem) ==
    LET position == PositionOfWorkItem(workItem)
        line == LineWithKey(position.lineKey)
        requires == line.steps[position.step].requires
        stepsCarried == {stepPosition \in DOMAIN line.steps : line.steps[stepPosition].label \in workItem.labels}
        mergeRequests == {mergeRequest \in syncedFloor.mergeRequests :
            mergeRequest.workItemId = workItem.id /\ mergeRequest.state # "closed"}
        warningWhen(isWrong, kind) == IF isWrong THEN {[kind |-> kind]} ELSE {}
    IN  warningWhen(Cardinality(stepsCarried) > 1, "several_steps")
        \cup {[kind |-> "check_failed", checkName |-> checkName] :
            checkName \in NamesOfFailedChecks(position.lineKey, workItem)}
        \cup warningWhen("merge_request" \in requires /\ mergeRequests = {}, "no_merge_request")
        \cup {[kind |-> "no_reviewer", repository |-> mergeRequest.repository] : mergeRequest \in
            {anyMergeRequest \in mergeRequests : "reviewer" \in requires /\ anyMergeRequest.reviewers = {}}}
        \cup warningWhen(workItem.dueDate = None /\ workItem.iteration = None, "no_due_date")

--------------------------------------------------------------------------------
(* What stands beside the stations *)

\* The number a work item carries after the priority prefix, for example 1 in `priority::1`: the smallest of several, none without one. A number the owner of GitLab wrote with spaces or zeros is left out here.
\* @code backend/crates/flow/src/line_floor/work_item_priority.rs::work_item_priority
PriorityOfWorkItem(workItem, priorityPrefix) ==
    LET priorities == {number \in Nat : priorityPrefix \o ToString(number) \in workItem.labels}
    IN  IF priorities = {}
        THEN None
        ELSE CHOOSE priority \in priorities : \A otherPriority \in priorities : priority <= otherPriority

\* The work items waiting in the storage of a line, the highest priority first, and whether there are too many. Of two with the same priority, the longest stored is first; too many is more than the capacity. It is none when the line has no storage.
\* @code backend/crates/flow/src/line_floor/storage_floor.rs::storage_floor
StoredWorkItems(line, now) ==
    LET stored == {workItem \in OpenWorkItems :
            LET position == PositionOfWorkItem(workItem)
            IN  position.kind = "in_storage" /\ position.lineKey = line.key}
        priorityOf(workItem) == PriorityOfWorkItem(workItem, line.storage.priorityPrefix)
        enteredAt(workItem) == PositionOfWorkItem(workItem).enteredAt
        hasHigherPriority(workItem, otherWorkItem) ==
            /\ priorityOf(workItem) # None
            /\ priorityOf(otherWorkItem) = None \/ priorityOf(workItem) < priorityOf(otherWorkItem)
        isBefore(workItem, otherWorkItem) ==
            \/ hasHigherPriority(workItem, otherWorkItem)
            \/ /\ priorityOf(workItem) = priorityOf(otherWorkItem)
               /\ \/ enteredAt(workItem) < enteredAt(otherWorkItem)
                  \/ enteredAt(workItem) = enteredAt(otherWorkItem) /\ workItem.id < otherWorkItem.id
        storedWorkItem(workItem) ==
            [workItemId |-> workItem.id,
             priority |-> priorityOf(workItem),
             minutesInStorage |-> WorkingMinutesBetween(enteredAt(workItem), now),
             namesOfFailedChecks |-> NamesOfFailedChecks(line.key, workItem)]
    IN  IF line.storage = None
        THEN None
        ELSE [isOverflowing |-> line.storage.capacity # None /\ Cardinality(stored) > line.storage.capacity,
              workItems |-> [position \in 1..Cardinality(stored) |->
                storedWorkItem(CHOOSE workItem \in stored :
                    Cardinality({otherWorkItem \in stored : isBefore(otherWorkItem, workItem)}) = position - 1)]]

\* For each iteration, the work items closed on a line, as the load of a rocket or a train. They are those closed during its dates; the rocket loading is that of the latest iteration that has started and is not over, those launched are of the iterations over.
\* @code backend/crates/flow/src/line_floor/silo.rs::silo
RocketsOfLine(line, now) ==
    LET today == now \div MinutesPerDay
        closedOnLine == {workItem \in syncedFloor.workItems :
            ~IsOpen(workItem) /\ LineAClosedWorkItemWasOn(workItem) = line.key}
        iterations == {workItem.iteration : workItem \in syncedFloor.workItems} \ {None}
        startedIterations == {iteration \in iterations :
            /\ iteration.startDate # None
            /\ iteration.dueDate # None
            /\ iteration.startDate <= today}
        rocket(iteration) ==
            [iteration |-> iteration,
             workItemIds |-> {workItem.id : workItem \in {closedWorkItem \in closedOnLine :
                /\ closedWorkItem.closedAt # None
                /\ closedWorkItem.closedAt \div MinutesPerDay \in iteration.startDate..iteration.dueDate}}]
        iterationsNotOver == {iteration \in startedIterations : iteration.dueDate >= today}
        latest(someIterations) == CHOOSE iteration \in someIterations : \A otherIteration \in someIterations :
            \/ otherIteration.startDate < iteration.startDate
            \/ /\ otherIteration.startDate = iteration.startDate
               /\ otherIteration.dueDate <= iteration.dueDate
    IN  [loadingRocket |-> IF iterationsNotOver = {} THEN None ELSE rocket(latest(iterationsNotOver)),
         launchedRockets |-> {rocket(iteration) : iteration \in startedIterations \ iterationsNotOver},
         closedWorkItemCount |-> Cardinality(closedOnLine)]

\* The features that have a card: those not closed at their source.
\* @code backend/crates/flow/src/work_item_with_history.rs::shown_features
ShownFeatures == {feature \in syncedFloor.features : feature.state # "closed"}

\* For each feature not closed, how many of its work items are released, open or not started, and where it is stuck. It is stuck once a work item has been at a step for more than twice the days expected, at the step of the one that is the most times over.
\* @code backend/crates/flow/src/feature_progress.rs::feature_progresses
ProgressOfFeatures(now) ==
    LET membersOf(feature) == {workItem \in syncedFloor.workItems :
            [workItemId |-> workItem.id, featureId |-> feature.id] \in syncedFloor.featureMemberships}
        membersIn(feature, kinds) == {workItem \in membersOf(feature) :
            IsOpen(workItem) /\ PositionOfWorkItem(workItem).kind \in kinds}
        notStartedKinds == {"in_storage", "parked", "spilled", "on_no_line"}
        isBeyondTwiceExpected(workItem) ==
            LET age == AgeOfWorkItem(workItem, now)
            IN  age.minutesInStep > 2 * age.expectedDays * MinutesPerDay
        linePosition(workItem) == CHOOSE position \in DOMAIN floorConfiguration.lines :
            floorConfiguration.lines[position].key = PositionOfWorkItem(workItem).lineKey
        standsBefore(workItem, otherWorkItem) ==
            \/ linePosition(workItem) < linePosition(otherWorkItem)
            \/ /\ linePosition(workItem) = linePosition(otherWorkItem)
               /\ PositionOfWorkItem(workItem).step <= PositionOfWorkItem(otherWorkItem).step
        isAtLeastAsLate(workItem, otherWorkItem) ==
            LET timesExpected == AgeOfWorkItem(workItem, now).minutesInStep
                    * AgeOfWorkItem(otherWorkItem, now).expectedDays
                otherTimesExpected == AgeOfWorkItem(otherWorkItem, now).minutesInStep
                    * AgeOfWorkItem(workItem, now).expectedDays
            IN  \/ timesExpected > otherTimesExpected
                \/ timesExpected = otherTimesExpected /\ standsBefore(workItem, otherWorkItem)
        latest(workItems) == CHOOSE workItem \in workItems : \A otherWorkItem \in workItems :
            isAtLeastAsLate(workItem, otherWorkItem)
        stuckAt(workItems) ==
            IF \E workItem \in workItems : isBeyondTwiceExpected(workItem)
            THEN LET position == PositionOfWorkItem(latest(workItems))
                 IN  [lineKey |-> position.lineKey, step |-> position.step]
            ELSE None
    IN  {[featureId |-> feature.id,
          releasedWorkItemCount |->
            Cardinality({workItem \in membersOf(feature) : LineThatReleasedWorkItem(workItem) # None}),
          openWorkItemCount |-> Cardinality(membersIn(feature, notStartedKinds \cup {"at_step"})),
          notStartedWorkItemCount |-> Cardinality(membersIn(feature, notStartedKinds)),
          stuckAt |-> stuckAt(membersIn(feature, {"at_step"}))] : feature \in ShownFeatures}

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

\* One line as the page draws it: its stations with their work items, and what stands beside them.
\* @code backend/crates/flow/src/line_floor.rs::line_floors
LineFloor(line, now) ==
    LET floorWorkItem(workItem) ==
            [workItemId |-> workItem.id,
             age |-> AgeOfWorkItem(workItem, now),
             deadlineStatus |-> DeadlineStatusOfWorkItem(workItem, now),
             warnings |-> WarningsOfWorkItem(workItem)]
        stationFloor(stepAddress) ==
            LET placed == WorkItemsInWorkOrWaiting(stepAddress)
            IN  [state |-> StateOfStation(stepAddress),
                 inWork |-> {floorWorkItem(workItem) : workItem \in placed.inWork},
                 waiting |-> {floorWorkItem(workItem) : workItem \in placed.waiting}]
        idsAt(workItems, position) ==
            {workItem.id : workItem \in {anyWorkItem \in workItems : PositionOfWorkItem(anyWorkItem) = position}}
    IN  [key |-> line.key,
         stationFloors |-> [step \in DOMAIN line.steps |-> stationFloor([lineKey |-> line.key, step |-> step])],
         exitCounts |-> [exit \in DOMAIN line.exits |-> Cardinality(
            idsAt(syncedFloor.workItems, [kind |-> "in_exit", lineKey |-> line.key, exit |-> exit]))],
         releasedWorkItemCount |->
            Cardinality({workItem \in syncedFloor.workItems : LineThatReleasedWorkItem(workItem) = line.key}),
         rockets |-> RocketsOfLine(line, now),
         spilledWorkItemIds |-> idsAt(OpenWorkItems, [kind |-> "spilled", lineKey |-> line.key]),
         parkedWorkItemIds |-> [parkedTank \in DOMAIN line.parkedTanks |->
            idsAt(OpenWorkItems, [kind |-> "parked", lineKey |-> line.key, parkedTank |-> parkedTank])],
         storage |-> StoredWorkItems(line, now)]

\* Everything the page needs to draw the floor as it stands now. Left out here: that the page may ask for the work items released since a moment only.
\* @code backend/crates/flow/src/floor_snapshot.rs::floor_snapshot
FloorSnapshot(now) ==
    LET countOpenIn(kinds) == Cardinality({workItem \in OpenWorkItems : PositionOfWorkItem(workItem).kind \in kinds})
        lines == floorConfiguration.lines
    IN  [lineFloors |-> [position \in DOMAIN lines |-> LineFloor(lines[position], now)],
         featureProgresses |-> ProgressOfFeatures(now),
         releasedWorkItemCount |->
            Cardinality({workItem \in syncedFloor.workItems : LineThatReleasedWorkItem(workItem) # None}),
         openWorkItemCount |-> Cardinality(OpenWorkItems),
         parkedWorkItemCount |-> countOpenIn({"parked"}),
         offFloorWorkItemCount |-> countOpenIn({"spilled", "on_no_line"}),
         orePatches |-> OrePatches]

\* The floor the page is given at this moment, or none while the configuration in force has a fault.
\* @code backend/crates/api/src/route/floor.rs::floor
ServedFloor(now) ==
    IF FloorConfigurationIsSound THEN FloorSnapshot(now) ELSE None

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

\* The owner can write any configuration; a run of TLC puts a few in this place.
\* @checking
ConfigurationsThatCanBeWritten == FloorConfiguration

\* The made-up work items can make any floor; a run of TLC puts a few in this place.
\* @checking
FloorsThatCanBeMadeUp == SyncedFloor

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
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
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
    /\ floorConfiguration' \in ConfigurationsThatCanBeWritten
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
    /\ \E syncedWorkItem \in SyncedWorkItem :
        LET workItem == syncedWorkItem.workItem
        IN  /\ \A labelChange \in syncedWorkItem.labelChanges : labelChange.workItemId = workItem.id
            /\ \A mergeRequest \in syncedWorkItem.mergeRequests : mergeRequest.workItemId = workItem.id
            /\ HaveDifferentIds(syncedWorkItem.features)
            /\ HaveDifferentIds(syncedWorkItem.mergeRequests)
            /\ syncedFloor' =
                    [workItems |-> {known \in syncedFloor.workItems : known.id # workItem.id} \cup {workItem},
                     labelChanges |-> syncedFloor.labelChanges \cup syncedWorkItem.labelChanges,
                     mergeRequests |-> MergeRequestsOnceSaved(syncedWorkItem.mergeRequests),
                     features |-> FeaturesOnceSaved(syncedWorkItem.features),
                     featureMemberships |->
                        {known \in syncedFloor.featureMemberships : known.workItemId # workItem.id}
                        \cup {[workItemId |-> workItem.id, featureId |-> feature.id] :
                            feature \in syncedWorkItem.features}]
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
    /\ \E sampleFloor \in FloorsThatCanBeMadeUp :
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

\* The line shown to hold a work item is the one that takes it by its main label and restriction, and none is shown when none takes it. A work item that a line takes is never left without one.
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

--------------------------------------------------------------------------------
(* The small world TLC tries. Nothing below is part of the model: each         *)
(* BackEnd_*.cfg puts some of these in the place of what has no end above.     *)

\* Every number of a run: small ones for ids, counts, days and dates, and the first minute of each day from 0 to 10.
\* @checking
TriedNumbers == 0..10 \cup {day * MinutesPerDay : day \in 0..10}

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
