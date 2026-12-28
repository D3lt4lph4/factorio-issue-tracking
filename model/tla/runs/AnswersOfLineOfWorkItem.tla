------------------------ MODULE AnswersOfLineOfWorkItem ------------------------
(* Writes out the line that the rules of LineOfWorkItem.tla give to every      *)
(* small work item on every small list of lines, one row of text per list and  *)
(* priority, so that a Rust test can ask the code the same questions. BackEnd  *)
(* answers with the same rules. Nothing is decided here: every answer comes    *)
(* from an operator of LineOfWorkItem.tla. The rows are described in           *)
(* README.md.                                                                  *)
EXTENDS PartsOfSyncedFloor, LineOfWorkItem, SmallListsOfLines, TLC

CONSTANTS
    MainLabels,             \* The labels a line can have as main label.
    EmailRestrictions,      \* What a line can ask of e-mail origin: {"true", "false"}, or {} to leave origin out.
    MaximumLineCount        \* A list has at most this many lines.

ASSUME EmailRestrictions \in {{}, {"true", "false"}}

--------------------------------------------------------------------------------
(* What is asked about *)

\* The restrictions a line is given.
\* @checking
WrittenRestrictions == {only \in LineOnly : only.byEmail \in EmailRestrictions \cup {None}}

\* @checking
WrittenLines == ListsOfLines(MainLabels, WrittenRestrictions, MaximumLineCount)

\* @checking
WrittenMainLabelPriorities == ListsOfMainLabels(MainLabels)

\* Every work item, with only what decides its line, and its client given.
\* @checking
PossibleWorkItems ==
    [labels : SUBSET MainLabels,
     client : ClientKeys \cup {None},
     createdByEmail : {"false"} \cup EmailRestrictions,
     state : WorkItemStates]

--------------------------------------------------------------------------------
(* The writing of lists *)

\* The texts one after the other, with the separator between two of them.
\* @checking
RECURSIVE Joined(_, _)
Joined(texts, separator) ==
    CASE Len(texts) = 0 -> ""
      [] Len(texts) = 1 -> texts[1]
      [] OTHER -> texts[1] \o separator \o Joined(Tail(texts), separator)

\* The members of a set in a list, each once, in an order that is the same at every run.
\* @checking
RECURSIVE Listed(_)
Listed(set) ==
    IF set = {} THEN <<>>
    ELSE LET member == CHOOSE anyMember \in set : TRUE
         IN  <<member>> \o Listed(set \ {member})

\* The columns of a row, the first of which tells what the row is.
\* @checking
Row(columns) == Joined(columns, " | ")

--------------------------------------------------------------------------------
(* The work items asked about, each known by its number in this list *)

\* Every work item asked about, in one list.
\* @checking
NumberedWorkItems == TLCEval(Listed(PossibleWorkItems))

\* The row of one work item.
\* @checking
WorkItemRow(workItemNumber) ==
    LET workItem == NumberedWorkItems[workItemNumber]
    IN  Row(<<"work item", ToString(workItemNumber), Joined(Listed(workItem.labels), " "), workItem.client,
              workItem.createdByEmail, workItem.state>>)

--------------------------------------------------------------------------------
(* The text of a configuration *)

\* The key of a line, its main label, and the client and the origin it is restricted to.
\* @checking
LineText(line) == Joined(<<line.key, line.mainLabel, line.only.client, line.only.byEmail>>, " ")

\* The lines in file order.
\* @checking
LinesText(lines) == Joined([lineIndex \in DOMAIN lines |-> LineText(lines[lineIndex])], " ; ")

--------------------------------------------------------------------------------
(* The text of the answers *)

\* Whether the configuration passes the checks, or each of the two checks that refuses it.
\* @checking
VerdictText(configuration) ==
    LET linesPass == ValidateMainLabels(configuration.lines)
        priorityPasses == ValidateMainLabelPriority(configuration.mainLabelPriority, configuration.lines)
    IN  CASE linesPass /\ priorityPasses -> "accepted"
          [] ~linesPass /\ priorityPasses -> "refused clashing_lines"
          [] linesPass /\ ~priorityPasses -> "refused faulty_priority"
          [] OTHER -> "refused clashing_lines faulty_priority"

\* Why there is no line, with the main labels the reason names.
\* @checking
NoLineReasonText(noLineReason) ==
    CASE noLineReason.kind = "no_main_label" -> noLineReason.kind
      [] noLineReason.kind = "main_labels_without_priority" ->
            noLineReason.kind \o " " \o Joined(noLineReason.mainLabels, " ")
      [] noLineReason.kind = "not_taken_by_lines_of_main_label" ->
            noLineReason.kind \o " " \o noLineReason.mainLabel

\* The main label that decides the line of the work item, or why there is none.
\* @checking
ChosenMainLabelText(configuration, workItem) ==
    LET chosen == ChosenMainLabel(configuration, workItem)
    IN  IF chosen.outcome = "ok" THEN "ok " \o chosen.mainLabel
        ELSE "err " \o NoLineReasonText(chosen.noLineReason)

\* The line that holds the work item, or why none does.
\* @checking
LineHoldingWorkItemText(configuration, workItem) ==
    LET holding == LineHoldingWorkItem(configuration, workItem)
    IN  IF holding.outcome = "ok" THEN "ok " \o holding.lineKey
        ELSE "err " \o NoLineReasonText(NoLineReason(configuration, workItem))

\* Each different answer once, followed by the numbers of the work items it is the answer for.
\* @checking
GroupedAnswers(answerTexts) ==
    LET isFirstOfItsAnswer(workItemNumber) ==
            \A earlierNumber \in 1..(workItemNumber - 1) : answerTexts[earlierNumber] # answerTexts[workItemNumber]
        workItemNumbers == [workItemNumber \in DOMAIN answerTexts |-> workItemNumber]
        firstNumbers == SelectSeq(workItemNumbers, isFirstOfItsAnswer)
        groupText(answerText) ==
            LET hasThisAnswer(workItemNumber) == answerTexts[workItemNumber] = answerText
                numbers == SelectSeq(workItemNumbers, hasThisAnswer)
            IN  answerText \o " = " \o Joined([position \in DOMAIN numbers |-> ToString(numbers[position])], " ")
    IN  Joined([position \in DOMAIN firstNumbers |-> groupText(answerTexts[firstNumbers[position]])], " ; ")

\* The row of one configuration. Only one that passes the checks can be in force, so only then are the work items asked
\* about.
\* @checking
ConfigurationRow(configuration) ==
    LET verdictText == VerdictText(configuration)
        questionColumns ==
            <<"configuration", LinesText(configuration.lines), Joined(configuration.mainLabelPriority, " "), verdictText>>
        chosenMainLabelTexts == TLCEval([workItemNumber \in DOMAIN NumberedWorkItems |->
            ChosenMainLabelText(configuration, NumberedWorkItems[workItemNumber])])
        lineHoldingWorkItemTexts == TLCEval([workItemNumber \in DOMAIN NumberedWorkItems |->
            LineHoldingWorkItemText(configuration, NumberedWorkItems[workItemNumber])])
    IN  IF verdictText = "accepted"
        THEN Row(questionColumns \o <<GroupedAnswers(chosenMainLabelTexts), GroupedAnswers(lineHoldingWorkItemTexts)>>)
        ELSE Row(questionColumns)

--------------------------------------------------------------------------------
(* The writing *)

\* The number of configurations written out, so that the test knows a file that was cut short.
\* @checking
WrittenConfigurationCount == Cardinality(WrittenLines) * Cardinality(WrittenMainLabelPriorities)

ASSUME \A workItemNumber \in DOMAIN NumberedWorkItems : PrintT(WorkItemRow(workItemNumber))

ASSUME
    \A lines \in WrittenLines : \A mainLabelPriority \in WrittenMainLabelPriorities :
        PrintT(ConfigurationRow([lines |-> lines, mainLabelPriority |-> mainLabelPriority]))

ASSUME PrintT(Row(<<"end", ToString(WrittenConfigurationCount)>>))
================================================================================
