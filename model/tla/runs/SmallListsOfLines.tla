--------------------------- MODULE SmallListsOfLines ---------------------------
(* The small lists that TLC tries: every list of a few lines and every         *)
(* priority.                                                                   *)
EXTENDS Naturals, FiniteSets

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
