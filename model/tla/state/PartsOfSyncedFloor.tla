-------------------------- MODULE PartsOfSyncedFloor ---------------------------
(* What the program keeps of GitLab, and of its copying from GitLab. A moment  *)
(* is a number of minutes and a date a number of days, both from the first     *)
(* minute of one Monday, in UTC.                                               *)
EXTENDS PartsOfFloorConfiguration

--------------------------------------------------------------------------------
(* The copy of GitLab *)

\* A time box a work item is planned in. Left out here: its title.
\* @code backend/crates/domain/src/iteration.rs::Iteration
Iteration == [startDate : Nat \cup {None}, dueDate : Nat \cup {None}]

\* The states of a work item.
\* @checking
WorkItemStates == {"opened", "closed"}

\* A work item as last read from GitLab. Left out here: its number, address, assignees, start date and last update.
\* @code backend/crates/domain/src/work_item.rs::WorkItem
WorkItem ==
    [id : Nat,
     projectPath : Seq(Texts),
     title : Texts,
     description : Texts \cup {None},
     labels : SUBSET Labels,
     state : WorkItemStates,
     createdByEmail : {"true", "false"},
     iteration : Iteration \cup {None},
     dueDate : Nat \cup {None},
     createdAt : Nat,
     closedAt : Nat \cup {None}]

\* A label put on a work item or taken off it, and when.
\* @code backend/crates/domain/src/label_change.rs::LabelChange
LabelChange ==
    [workItemId : Nat,
     label : Labels,
     action : {"added", "removed"},
     changedAt : Nat]

\* A merge request linked to a work item. Left out here: its number, title, address and dates.
\* @code backend/crates/domain/src/merge_request.rs::MergeRequest
MergeRequest ==
    [id : Nat,
     workItemId : Nat \cup {None},
     repository : Texts,
     state : {"opened", "locked", "merged", "closed"},
     reviewers : SUBSET Texts]

\* A group of work items across lines; its state is none when GitLab did not tell it. Left out here: its title and address.
\* @code backend/crates/domain/src/feature.rs::Feature
Feature == [id : Nat, state : {"opened", "closed", None}]

\* One work item belonging to one feature.
\* @code backend/crates/domain/src/feature_membership.rs::FeatureMembership
FeatureMembership == [workItemId : Nat, featureId : Nat]

\* A work item together with everything a sync run reads about it, saved as one.
\* @code backend/crates/domain/src/synced_work_item.rs::SyncedWorkItem
SyncedWorkItem ==
    [workItem : WorkItem,
     labelChanges : SUBSET LabelChange,
     mergeRequests : SUBSET MergeRequest,
     features : SUBSET Feature]

\* Everything copied from GitLab.
\* @code backend/crates/domain/src/synced_floor.rs::SyncedFloor
SyncedFloor ==
    [workItems : SUBSET WorkItem,
     labelChanges : SUBSET LabelChange,
     mergeRequests : SUBSET MergeRequest,
     features : SUBSET Feature,
     featureMemberships : SUBSET FeatureMembership]

--------------------------------------------------------------------------------
(* The copying *)

\* Up to when one group or project was read: the start of the last sync run that read it to the end.
\* @code backend/crates/store/src/gitlab_scope_part.rs::save_last_read_at
LastReadingOfGitlab == [gitlabScopePart : GitlabScopePart, lastReadAt : Nat]

\* One copying from GitLab. Left out here: when it ended, what it counted, and why it failed.
\* @code backend/crates/domain/src/sync_run.rs::SyncRun
\* @code backend/crates/domain/src/sync_run.rs::SyncState
SyncRun == [id : Nat, state : {"running", "succeeded", "failed"}, startedAt : Nat]
================================================================================
