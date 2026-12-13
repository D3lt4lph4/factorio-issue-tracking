use std::collections::HashMap;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};

use crate::http_api::issue_json::issue_json;
use crate::http_api::page_of_list::page_of_list;
use crate::http_api::simulator_state::SimulatorState;
use crate::world::simulated_issue::SimulatedIssue;

/// The issues satisfying `in_place`, filtered by `state` (default all) and `updated_after` when the query has them, one page of them.
pub fn issue_listing(
    state: &SimulatorState,
    query: &HashMap<String, String>,
    in_place: impl Fn(&SimulatedIssue) -> bool,
) -> Response {
    let updated_after = match query
        .get("updated_after")
        .map(|value| DateTime::parse_from_rfc3339(value))
    {
        None => None,
        Some(Ok(instant)) => Some(instant.with_timezone(&Utc)),
        Some(Err(_)) => {
            return (StatusCode::BAD_REQUEST, "updated_after is not a date").into_response();
        }
    };
    let wanted_state = query.get("state").map(String::as_str).unwrap_or("all");
    let world = state.world.lock().expect("the world lock is not poisoned");
    let items = world
        .issues
        .iter()
        .filter(|issue| in_place(issue))
        .filter(|issue| match wanted_state {
            "opened" => !issue.closed,
            "closed" => issue.closed,
            _ => true,
        })
        .filter(|issue| updated_after.is_none_or(|since| issue.updated_at >= since))
        .map(|issue| issue_json(&world, &state.setup, issue))
        .collect();
    page_of_list(items, query)
}
