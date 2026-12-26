use crate::world::World;
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::sync::MutexGuard;

use crate::http_api::gitlab::issue_json::issue_json;
use crate::http_api::gitlab::page_of_list::{PageQuery, page_of_list};
use crate::http_api::gitlab::refusal::bad_request;
use crate::http_api::simulator_state::SimulatorState;
use crate::world::issue::Issue;

/// Which issues a list endpoint is asked for; the other parameters GitLab knows are ignored.
#[derive(Debug, Deserialize)]
pub struct IssueListQuery {
    /// `opened` or `closed`; anything else, or nothing, asks for both.
    state: Option<String>,
    /// Only the issues changed at or after this instant.
    updated_after: Option<String>,
    #[serde(flatten)]
    page_query: PageQuery,
}

/// One page of the issues that are in scope (in the asked group or project) and match the query.
pub fn issue_listing(
    simulator_state: &SimulatorState,
    issue_list_query: &IssueListQuery,
    is_in_scope: impl Fn(&Issue) -> bool,
) -> Response {
    let updated_after: Option<DateTime<Utc>> = match &issue_list_query.updated_after {
        None => None,
        Some(given_text) => match DateTime::parse_from_rfc3339(given_text) {
            Ok(instant) => Some(instant.with_timezone(&Utc)),
            Err(error) => {
                return bad_request(
                    "updated_after is not a date",
                    &format!("listing issues: updated_after is `{given_text}`: {error}"),
                );
            }
        },
    };
    let world: MutexGuard<'_, World> = simulator_state.locked_world();
    let issues_json: Vec<serde_json::Value> = world
        .issues
        .iter()
        .filter(|issue: &&Issue| is_in_scope(issue))
        .filter(|issue: &&Issue| is_in_state(issue, issue_list_query.state.as_deref()))
        .filter(|issue: &&Issue| {
            updated_after.is_none_or(|instant: DateTime<Utc>| issue.updated_at >= instant)
        })
        .map(|issue: &Issue| issue_json(&world, &simulator_state.gitlab_layout, issue))
        .collect();
    page_of_list(issues_json, &issue_list_query.page_query)
}

fn is_in_state(issue: &Issue, asked_state: Option<&str>) -> bool {
    match asked_state {
        Some("opened") => !issue.is_closed(),
        Some("closed") => issue.is_closed(),
        _ => true,
    }
}
