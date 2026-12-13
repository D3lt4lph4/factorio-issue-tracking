use std::collections::HashMap;

use axum::Json;
use axum::response::{IntoResponse, Response};
use serde_json::Value;

const DEFAULT_PER_PAGE: usize = 20;
const MOST_PER_PAGE: usize = 100;

/// One page of a list endpoint, as GitLab answers: the items, `x-next-page` (empty on the last page) and `x-total`.
pub fn page_of_list(items: Vec<Value>, query: &HashMap<String, String>) -> Response {
    let number = |name: &str, default: usize| {
        query
            .get(name)
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(default)
    };
    let page = number("page", 1);
    let per_page = number("per_page", DEFAULT_PER_PAGE).min(MOST_PER_PAGE);
    let total = items.len();
    let shown: Vec<Value> = items
        .into_iter()
        .skip((page - 1) * per_page)
        .take(per_page)
        .collect();
    let next_page = if page * per_page < total {
        (page + 1).to_string()
    } else {
        String::new()
    };
    (
        [("x-next-page", next_page), ("x-total", total.to_string())],
        Json(shown),
    )
        .into_response()
}
