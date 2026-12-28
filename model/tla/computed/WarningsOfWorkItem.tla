-------------------------- MODULE WarningsOfWorkItem ---------------------------
(* What a work item lacks or breaks.                                           *)
EXTENDS PlaceOfWorkItem, DeclaredRulesOnTexts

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
================================================================================
