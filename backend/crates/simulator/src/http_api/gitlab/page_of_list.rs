use axum::Json;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::Value;

const DEFAULT_COUNT_PER_PAGE: usize = 20;
const MAXIMUM_COUNT_PER_PAGE: usize = 100;

/// Which page of a list is asked for. As in GitLab, a text that is no positive number counts as not given.
#[derive(Debug, Deserialize)]
pub struct PageQuery {
    page: Option<String>,
    per_page: Option<String>,
}

impl PageQuery {
    fn page_number(&self) -> usize {
        positive_number(self.page.as_deref()).unwrap_or(1)
    }

    fn count_per_page(&self) -> usize {
        positive_number(self.per_page.as_deref())
            .unwrap_or(DEFAULT_COUNT_PER_PAGE)
            .min(MAXIMUM_COUNT_PER_PAGE)
    }
}

fn positive_number(given_text: Option<&str>) -> Option<usize> {
    given_text?
        .parse()
        .ok()
        .filter(|number: &usize| *number > 0)
}

/// One page of a list endpoint, as GitLab answers: what is on the page, `x-next-page` (empty on the last page) and `x-total`.
pub fn page_of_list(whole_list: Vec<Value>, page_query: &PageQuery) -> Response {
    let page_number: usize = page_query.page_number();
    let count_per_page: usize = page_query.count_per_page();
    let whole_list_length: usize = whole_list.len();
    let listed_on_page: Vec<Value> = whole_list
        .into_iter()
        .skip((page_number - 1) * count_per_page)
        .take(count_per_page)
        .collect();
    let next_page_number: String = if page_number * count_per_page < whole_list_length {
        (page_number + 1).to_string()
    } else {
        String::new()
    };
    let page_headers: [(&str, String); 2] = [
        ("x-next-page", next_page_number),
        ("x-total", whole_list_length.to_string()),
    ];
    (page_headers, Json(listed_on_page)).into_response()
}
