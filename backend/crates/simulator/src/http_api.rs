//! The HTTP side: the GitLab REST v4 paths the `factory-gitlab` client reads, plus `/simulator` for looking at and advancing the world. One file per endpoint.

pub mod advance_now;
pub mod group_epics;
pub mod group_issues;
pub mod issue_json;
pub mod issue_listing;
pub mod label_events_of_issue;
pub mod page_of_list;
pub mod project_issues;
pub mod related_merge_requests_of_issue;
pub mod simulator_router;
pub mod simulator_state;
pub mod simulator_summary;
