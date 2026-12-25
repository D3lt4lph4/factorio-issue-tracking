//! The paths of GitLab, one file per endpoint, and the JSON they answer.

pub mod group_epics;
pub mod group_issues;
pub mod label_events_of_issue;
pub mod project_issues;
pub mod related_merge_requests_of_issue;

mod epic_json;
mod issue_json;
mod issue_listing;
mod iteration_json;
mod made_up_ids;
mod page_of_list;
mod refusal;
mod user_json;
mod web_address;
