use crate::gitlab_layout::GitlabLayout;
use crate::world::World;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use std::sync::Arc;
use std::sync::MutexGuard;

use crate::http_api::gitlab::epic_json::listed_epic_json;
use crate::http_api::gitlab::page_of_list::{PageQuery, page_of_list};
use crate::http_api::gitlab::refusal::not_found;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/groups/{group}/epics`: every feature of the world as an open epic when features are epics, none otherwise.
/// The simulator never closes an epic.
pub async fn group_epics(
    State(simulator_state): State<SimulatorState>,
    Path(group_path): Path<String>,
    Query(page_query): Query<PageQuery>,
) -> Response {
    let gitlab_layout: &Arc<GitlabLayout> = &simulator_state.gitlab_layout;
    if !gitlab_layout.knows_group(&group_path) {
        return not_found(&format!(
            "listing the epics of the group `{group_path}`: it is not in the configuration"
        ));
    }
    let world: MutexGuard<'_, World> = simulator_state.locked_world();
    let epics_json: Vec<serde_json::Value> = match gitlab_layout.feature_source {
        FeatureSourcePlan::Epic => (0..world.features.len())
            .map(|feature_index: usize| listed_epic_json(&world, gitlab_layout, feature_index))
            .collect(),
        FeatureSourcePlan::LabelPrefix { .. } | FeatureSourcePlan::Parent => Vec::new(),
    };
    page_of_list(epics_json, &page_query)
}
