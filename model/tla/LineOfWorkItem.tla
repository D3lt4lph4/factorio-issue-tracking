---------------------------- MODULE LineOfWorkItem ----------------------------
(* The rules that give a work item its line, for BackEnd.tla, and for          *)
(* AnswersOfLineOfWorkItem.tla, which writes their answers for the Rust tests. *)
(* They look at a line only through its key, its main label and its            *)
(* restriction, whatever else the line has. A work item comes with its client. *)
EXTENDS Naturals, Sequences, FiniteSets, TLC

CONSTANT
    ClientKeys              \* The clients the owner can write in a configuration, by their key.

\* Stands for something absent.
\* @checking
None == "none"

ASSUME None \notin ClientKeys

\* The set of the values of a list.
\* @checking
Members(list) == {list[position] : position \in DOMAIN list}

\* The first position of the list whose value is one of these; asked only when there is one.
\* @checking
FirstPositionOf(list, values) ==
    CHOOSE position \in DOMAIN list :
        /\ list[position] \in values
        /\ \A earlierPosition \in 1..(position - 1) : list[earlierPosition] \notin values

--------------------------------------------------------------------------------
(* The restriction of a line *)

\* The restriction of a line: the client and the origin (by e-mail or not) of the work items it takes, none for any.
\* @code backend/crates/domain/src/line.rs::LineOnly
LineOnly == [client : ClientKeys \cup {None}, byEmail : {"true", "false", None}]

\* What a line has when it restricts neither client nor origin.
\* @checking
Unrestricted == [client |-> None, byEmail |-> None]

\* The restriction lets the work item in: its client and its origin are those asked for, where one is asked for.
\* @code backend/crates/flow/src/line_holding_work_item.rs::restriction_takes
RestrictionTakes(only, workItem) ==
    /\ only.client # None => workItem.client = only.client
    /\ only.byEmail # None => workItem.createdByEmail = only.byEmail

--------------------------------------------------------------------------------
(* Lines that may not stand together *)

\* Some work item can be taken by both restrictions: they do not name two clients, and do not take opposite origins.
\* @code backend/crates/config/src/validate_main_labels.rs::can_take_the_same_work_item
CanTakeTheSameWorkItem(only, otherOnly) ==
    LET clientsDiffer ==
            only.client # None /\ otherOnly.client # None /\ only.client # otherOnly.client
        oneTakesEmailsAndTheOtherDoesNot ==
            only.byEmail # None /\ otherOnly.byEmail # None /\ only.byEmail # otherOnly.byEmail
    IN  ~clientsDiffer /\ ~oneTakesEmailsAndTheOtherDoesNot

\* A work item could be on either of the two lines, so they may not stand together.
\* @code backend/crates/config/src/validate_main_labels.rs::clash_of_lines
ClashOfLines(line, otherLine) ==
    /\ line.mainLabel = otherLine.mainLabel
    /\ \/ line.only = Unrestricted /\ otherLine.only = Unrestricted
       \/ /\ line.only # Unrestricted
          /\ otherLine.only # Unrestricted
          /\ CanTakeTheSameWorkItem(line.only, otherLine.only)

\* No two lines with the same main label could take the same work item; every pair of lines is compared.
\* @code backend/crates/config/src/validate_main_labels.rs::validate_main_labels
ValidateMainLabels(lines) ==
    \A laterIndex \in DOMAIN lines : \A earlierIndex \in 1..(laterIndex - 1) :
        ~ClashOfLines(lines[earlierIndex], lines[laterIndex])

\* The priority lists main labels of lines, each once; it may leave some out.
\* @code backend/crates/config/src/validate_main_label_priority.rs::validate_main_label_priority
ValidateMainLabelPriority(mainLabelPriority, lines) ==
    \A position \in DOMAIN mainLabelPriority :
        /\ \A earlierPosition \in 1..(position - 1) :
            mainLabelPriority[earlierPosition] # mainLabelPriority[position]
        /\ \E lineIndex \in DOMAIN lines : lines[lineIndex].mainLabel = mainLabelPriority[position]

--------------------------------------------------------------------------------
(* The line of a work item *)

\* The main labels of the lines that the work item carries, each once, in the order of the lines.
\* @code backend/crates/flow/src/chosen_main_label.rs::carried_main_labels
CarriedMainLabels(lines, workItem) ==
    LET isFirstOfItsMainLabel(line) ==
            \E lineIndex \in DOMAIN lines :
                /\ lines[lineIndex] = line
                /\ \A earlierIndex \in 1..(lineIndex - 1) : lines[earlierIndex].mainLabel # line.mainLabel
        isCarried(line) == line.mainLabel \in workItem.labels /\ isFirstOfItsMainLabel(line)
        carriedLines == SelectSeq(lines, isCarried)
    IN  [position \in 1..Len(carriedLines) |-> carriedLines[position].mainLabel]

\* The only main label a work item carries, or the one the priority list puts before all the others it carries, or why there is none.
\* @code backend/crates/flow/src/chosen_main_label.rs::chosen_main_label
ChosenMainLabel(configuration, workItem) ==
    LET carriedMainLabels == CarriedMainLabels(configuration.lines, workItem)
        priority == configuration.mainLabelPriority
    IN  CASE Len(carriedMainLabels) = 0 ->
                [outcome |-> "err", noLineReason |-> [kind |-> "no_main_label"]]
          [] Len(carriedMainLabels) = 1 ->
                [outcome |-> "ok", mainLabel |-> carriedMainLabels[1]]
          [] OTHER ->
                IF Members(carriedMainLabels) \subseteq Members(priority)
                THEN [outcome |-> "ok",
                      mainLabel |-> priority[FirstPositionOf(priority, Members(carriedMainLabels))]]
                ELSE [outcome |-> "err",
                      noLineReason |-> [kind |-> "main_labels_without_priority",
                                        mainLabels |-> carriedMainLabels]]

\* Of the lines with this main label, the one whose restriction takes the work item, else the one without a restriction, or why none of them holds it.
\* @code backend/crates/flow/src/line_holding_work_item.rs::line_of_main_label_taking
LineOfMainLabelTaking(configuration, mainLabel, workItem) ==
    LET lines == configuration.lines
        restrictedLinesTakingIt == {lineIndex \in DOMAIN lines :
            /\ lines[lineIndex].mainLabel = mainLabel
            /\ lines[lineIndex].only # Unrestricted
            /\ RestrictionTakes(lines[lineIndex].only, workItem)}
        unrestrictedLines == {lineIndex \in DOMAIN lines :
            /\ lines[lineIndex].mainLabel = mainLabel
            /\ lines[lineIndex].only = Unrestricted}
        first(lineIndexes) == CHOOSE lineIndex \in lineIndexes :
            \A otherIndex \in lineIndexes : lineIndex <= otherIndex
    IN  CASE restrictedLinesTakingIt # {} ->
                [outcome |-> "ok", lineKey |-> lines[first(restrictedLinesTakingIt)].key]
          [] restrictedLinesTakingIt = {} /\ unrestrictedLines # {} ->
                [outcome |-> "ok", lineKey |-> lines[first(unrestrictedLines)].key]
          [] OTHER ->
                [outcome |-> "err",
                 noLineReason |-> [kind |-> "not_taken_by_lines_of_main_label", mainLabel |-> mainLabel]]

\* The line of the chosen main label whose restriction takes the work item, else the one without a restriction, or why no line holds it.
\* @code backend/crates/flow/src/line_holding_work_item.rs::line_holding_work_item
\* @code backend/crates/flow/src/no_line_reason.rs::NoLineReason
LineHoldingWorkItem(configuration, workItem) ==
    LET chosen == ChosenMainLabel(configuration, workItem)
    IN  IF chosen.outcome = "err"
        THEN chosen
        ELSE LineOfMainLabelTaking(configuration, chosen.mainLabel, workItem)

\* Why no line holds a work item; asked only of a work item that no line holds.
\* @code backend/crates/flow/src/no_line_reason.rs::NoLineReason
NoLineReason(configuration, workItem) == LineHoldingWorkItem(configuration, workItem).noLineReason

\* The states of a work item.
\* @checking
WorkItemStates == {"opened", "closed"}

\* Any work item that is not closed is open.
\* @code backend/crates/flow/src/work_item_state.rs::is_open
IsOpen(workItem) == workItem.state # "closed"

\* An open work item that no line holds is ore.
\* @code backend/crates/flow/src/ore_patches/ore_work_item.rs::ore_work_item
IsOre(configuration, workItem) ==
    IsOpen(workItem) /\ LineHoldingWorkItem(configuration, workItem).outcome = "err"

--------------------------------------------------------------------------------
(* The rule of the product, against which the choice of the code is judged *)

\* The lines a work item could be on, told without choosing one: those of its chosen main label whose restriction takes it, and those without a restriction when no restricted one takes it. It stands for no function of the code, on purpose: the choice of the code is judged against it.
LinesTakingWorkItem(configuration, workItem) ==
    LET chosen == ChosenMainLabel(configuration, workItem)
        linesOfMainLabel == IF chosen.outcome = "err" THEN {} ELSE
            {line \in Members(configuration.lines) : line.mainLabel = chosen.mainLabel}
        restrictedLinesTakingIt == {line \in linesOfMainLabel :
            line.only # Unrestricted /\ RestrictionTakes(line.only, workItem)}
    IN  IF restrictedLinesTakingIt # {}
        THEN restrictedLinesTakingIt
        ELSE {line \in linesOfMainLabel : line.only = Unrestricted}

\* No second line could take the work item, so the order of the lines in the file never decides.
IsTakenByAtMostOneLine(configuration, workItem) ==
    Cardinality(LinesTakingWorkItem(configuration, workItem)) <= 1

\* The line the code picks for the work item is a line that takes it, and it picks none only when none takes it.
IsHeldByLineTakingIt(configuration, workItem) ==
    LET holding == LineHoldingWorkItem(configuration, workItem)
        linesTakingIt == LinesTakingWorkItem(configuration, workItem)
    IN  IF holding.outcome = "ok"
        THEN \E line \in linesTakingIt : line.key = holding.lineKey
        ELSE linesTakingIt = {}

--------------------------------------------------------------------------------
(* The small lists that TLC tries: every list of a few lines and every priority *)

\* The key of a line, told by its position in the list.
\* @checking
LineKeyAt(lineIndex) == <<"line1", "line2", "line3">>[lineIndex]

\* Every list of lines with these main labels and restrictions, clashing or not; a line has here only what gives a work item its line.
\* @checking
ListsOfLines(mainLabels, restrictions, maximumLineCount) ==
    UNION {
        {[lineIndex \in 1..lineCount |->
            [key |-> LineKeyAt(lineIndex),
             mainLabel |-> lineChoices[lineIndex].mainLabel,
             only |-> lineChoices[lineIndex].only]] :
                lineChoices \in [1..lineCount -> [mainLabel : mainLabels, only : restrictions]]} :
        lineCount \in 1..maximumLineCount}

\* Every priority list of these main labels, a label twice or a label of no line included.
\* @checking
ListsOfMainLabels(mainLabels) ==
    UNION {[1..labelCount -> mainLabels] : labelCount \in 0..Cardinality(mainLabels)}
================================================================================
