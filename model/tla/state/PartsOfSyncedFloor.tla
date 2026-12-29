-------------------------- MODULE PartsOfSyncedFloor ---------------------------
(* What the program keeps of GitLab, and of its copying from GitLab. A moment  *)
(* is a number of minutes and a date a number of days, both from the first     *)
(* minute of one Monday, in UTC.                                               *)
EXTENDS PartsOfFloorConfiguration

--------------------------------------------------------------------------------
(* The copy of GitLab *)

\* A time box a work item is planned in. Left out here: its title.
\* @code backend/crates/domain/src/aggregates/synced_work_item/iteration.rs::Iteration
Iteration == [startDate : Nat \cup {None}, dueDate : Nat \cup {None}]

\* The states of a work item.
\* @checking
WorkItemStates == {"opened", "closed"}

\* A work item as last read from GitLab. Left out here: its number, address, assignees, start date and last update.
\* @code backend/crates/domain/src/aggregates/synced_work_item/work_item.rs::WorkItem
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

\* A label put on a work item or taken off it, and when. Left out here: the id of the work item, which holds it.
\* @code backend/crates/domain/src/aggregates/synced_work_item/label_change.rs::LabelChange
LabelChange ==
    [label : Labels,
     action : {"added", "removed"},
     changedAt : Nat]

\* A merge request linked to a work item, as it was when that work item was last read. One linked to several work items is held by each. Left out here: the id of the work item, which holds it, and its number, title, address and dates.
\* @code backend/crates/domain/src/aggregates/synced_work_item/merge_request.rs::MergeRequest
MergeRequest ==
    [id : Nat,
     repository : Texts,
     state : {"opened", "locked", "merged", "closed"},
     reviewers : SUBSET Texts]

\* A group of work items across lines. Its id is what names it where the configured way of finding features finds it: the id of the epic, the whole label, or the id of the parent. Its state is none when GitLab did not tell it. Left out here: its title and address.
\* @code backend/crates/domain/src/aggregates/feature.rs::Feature
Feature == [id : Texts, state : {"opened", "closed", None}]

\* The belonging of a work item to one feature, named by the id of the feature. Left out here: the id of the work item, which holds it.
\* @code backend/crates/domain/src/aggregates/synced_work_item/feature_membership.rs::FeatureMembership
FeatureMembership == [featureId : Texts]

\* A work item kept with everything that is only its own: its label changes, its merge requests and its feature memberships. It is loaded and saved as one.
\* @code backend/crates/domain/src/aggregates/synced_work_item.rs::SyncedWorkItem
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/synced_work_item.rs::save
SyncedWorkItem ==
    [workItem : WorkItem,
     labelChanges : SUBSET LabelChange,
     mergeRequests : SUBSET MergeRequest,
     featureMemberships : SUBSET FeatureMembership]

--------------------------------------------------------------------------------
(* The copying *)

\* Up to when one group or project was read: the start of the last sync run that read it to the end.
\* @code backend/crates/domain/src/aggregates/last_reading_of_gitlab.rs::LastReadingOfGitlab
\* @code backend/crates/infrastructure/postgres/src/repositories/copy_of_gitlab/gitlab_scope_part.rs::save_last_read_at
LastReadingOfGitlab == [gitlabScopePart : GitlabScopePart, lastReadAt : Nat]

\* One copying from GitLab. Left out here: when it ended, what it counted, and why it failed.
\* @code backend/crates/domain/src/aggregates/sync_run.rs::SyncRun
\* @code backend/crates/domain/src/aggregates/sync_run/sync_state.rs::SyncState
SyncRun == [id : Nat, state : {"running", "succeeded", "failed"}, startedAt : Nat]
================================================================================
