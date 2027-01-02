use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::http::header::{ACCEPT, CONTENT_TYPE, VARY};
use axum::http::{HeaderMap, HeaderValue};
use axum::response::{IntoResponse, Response};
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::use_cases::queries;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_floor_configuration_document::written_of_floor_configuration::written_of_floor_configuration;
use factory_floor_configuration_document::yaml_document::yaml_of;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::route::floor_configuration::read_floor_plan::read_floor_plan;
use crate::http::route::floor_configuration::selection_of_floor_configuration::SelectionOfFloorConfiguration;
use crate::http::selection_in_address::{SelectionInAddress, asked_selection};

const ROUTE: &str = "GET /api/floor-configuration";
const YAML_MEDIA_TYPE: &str = "application/yaml";

/// GET /api/floor-configuration: the configuration in force as written, in JSON. For a request that accepts
/// `application/yaml` by name, it is the text of a `factory.yaml`, without comments, which are not stored. 404 when there
/// is none yet. With `?only=floor-plan`, the floor plan, in JSON whatever the request accepts. 400 for any other `only`.
pub async fn read_floor_configuration(
    State(app_state): State<AppState>,
    selection_in_address: Result<
        Query<SelectionInAddress<SelectionOfFloorConfiguration>>,
        QueryRejection,
    >,
    request_headers: HeaderMap,
) -> Result<Response, ApiError> {
    match asked_selection(ROUTE, selection_in_address)? {
        None => configuration_as_written(&app_state, accepts_yaml_by_name(&request_headers)).await,
        Some(SelectionOfFloorConfiguration::FloorPlan) => read_floor_plan(&app_state)
            .await
            .map(IntoResponse::into_response),
    }
}

async fn configuration_as_written(
    app_state: &AppState,
    asks_for_yaml: bool,
) -> Result<Response, ApiError> {
    let floor_configuration: FloorConfiguration =
        queries::floor_configuration::floor_configuration(app_state.floor_configurations.as_ref())
            .await
            .map_err(|error: ConfigurationInForceError| {
                ApiError::without_configuration(failed_loading(asks_for_yaml), error)
            })?;
    let answer: Response = if asks_for_yaml {
        (
            [(CONTENT_TYPE, YAML_MEDIA_TYPE)],
            yaml_of(&floor_configuration),
        )
            .into_response()
    } else {
        Json(written_of_floor_configuration(floor_configuration)).into_response()
    };
    // The address has two answers: a cache must not give one for the other.
    Ok(([(VARY, "accept")], answer).into_response())
}

fn failed_loading(asks_for_yaml: bool) -> FailedAction {
    FailedAction {
        route: ROUTE,
        action: "loading the configuration in force",
        user_message: if asks_for_yaml {
            "The configuration could not be exported"
        } else {
            "The configuration could not be loaded"
        },
    }
}

/// Whether YAML is one of the media types the request names. Their order and their weights (`q=`) are not looked at, and
/// `*/*` does not name it.
fn accepts_yaml_by_name(request_headers: &HeaderMap) -> bool {
    request_headers
        .get_all(ACCEPT)
        .iter()
        .filter_map(|accepted: &HeaderValue| accepted.to_str().ok())
        .flat_map(|accepted: &str| accepted.split(','))
        .filter_map(|media_range: &str| media_range.split(';').next())
        .any(|media_type: &str| media_type.trim().eq_ignore_ascii_case(YAML_MEDIA_TYPE))
}
