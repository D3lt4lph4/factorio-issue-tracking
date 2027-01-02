use axum::extract::Query;
use axum::extract::rejection::QueryRejection;
use axum::http::StatusCode;
use serde::Deserialize;

use crate::http::api_error::ApiError;

/// What an address says after `?only=`: the selection asked for, of the variable the address names. Absent, the whole
/// variable is asked for. `Selection` is the closed list of those the variable has.
#[derive(Debug, Deserialize)]
pub struct SelectionInAddress<Selection> {
    only: Option<Selection>,
}

/// `None` when the whole variable is asked for. 400 when the variable has no selection of that name.
pub fn asked_selection<Selection>(
    route: &str,
    selection_in_address: Result<Query<SelectionInAddress<Selection>>, QueryRejection>,
) -> Result<Option<Selection>, ApiError> {
    match selection_in_address {
        Ok(Query(SelectionInAddress { only })) => Ok(only),
        Err(query_rejection) => {
            tracing::warn!(
                "{route}: reading what is asked for with `only`: {}",
                query_rejection.body_text()
            );
            Err(ApiError {
                status: StatusCode::BAD_REQUEST,
                error_message: "This address does not know what is asked for with `only`."
                    .to_string(),
            })
        }
    }
}
