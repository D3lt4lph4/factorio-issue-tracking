pub mod line_summary;
mod positions_in_world;

use serde::Serialize;

use crate::gitlab_layout::GitlabLayout;
use crate::http_api::simulator_requests::world_summary::line_summary::LineSummary;
use crate::http_api::simulator_requests::world_summary::positions_in_world::PositionsInWorld;
use crate::world::World;
use crate::world::issue::Issue;

/// How many issues sit where. Its JSON keys are fixed: scripts read them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorldSummary {
    pub advance_count: u32,
    #[serde(rename = "open_work_items")]
    pub open_issue_count: usize,
    #[serde(rename = "closed_work_items")]
    pub closed_issue_count: usize,
    #[serde(rename = "features")]
    pub feature_count: usize,
    #[serde(rename = "lines")]
    pub line_summaries: Vec<LineSummary>,
}

impl WorldSummary {
    pub fn of(world: &World, gitlab_layout: &GitlabLayout) -> Self {
        let (closed_issues, open_issues): (Vec<&Issue>, Vec<&Issue>) = world
            .issues
            .iter()
            .partition(|issue: &&Issue| issue.is_closed());
        let positions_in_world: PositionsInWorld =
            PositionsInWorld::of(gitlab_layout, &open_issues, &closed_issues);
        Self {
            advance_count: world.advance_count,
            open_issue_count: open_issues.len(),
            closed_issue_count: closed_issues.len(),
            feature_count: world.features.len(),
            line_summaries: (0..gitlab_layout.simulated_lines.len())
                .map(|line_index: usize| {
                    LineSummary::of(&positions_in_world, gitlab_layout, line_index)
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http_api::simulator_requests::world_summary::line_summary::LabelCount;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, FEATURE_COUNT, STORED_ISSUE_COUNT, example_layout, example_world,
    };
    use factory_domain::label::Label;

    fn example_summary() -> WorldSummary {
        let gitlab_layout: GitlabLayout = example_layout();
        WorldSummary::of(&example_world(&gitlab_layout), &gitlab_layout)
    }

    #[test]
    fn the_summary_has_every_line_of_the_configuration() {
        let line_keys: Vec<String> = example_summary()
            .line_summaries
            .into_iter()
            .map(|line_summary: LineSummary| line_summary.key)
            .collect();
        assert_eq!(
            line_keys,
            ["functional", "bugs", "technical", "development"]
        );
    }

    #[test]
    fn the_stored_issues_are_counted_under_the_label_of_the_storage() {
        let world_summary: WorldSummary = example_summary();
        let stored_label_count: &LabelCount = world_summary.line_summaries[DEVELOPMENT_LINE_INDEX]
            .stored_label_count
            .as_ref()
            .unwrap();
        assert_eq!(stored_label_count.label, Label::from("dev::backlog"));
        assert_eq!(stored_label_count.issue_count, STORED_ISSUE_COUNT);
    }

    #[test]
    fn every_open_issue_is_counted_in_one_storage_or_at_one_step() {
        let world_summary: WorldSummary = example_summary();
        let counted_issue_count: usize = world_summary
            .line_summaries
            .iter()
            .flat_map(|line_summary: &LineSummary| {
                line_summary
                    .step_label_counts
                    .iter()
                    .chain(&line_summary.stored_label_count)
            })
            .map(|label_count: &LabelCount| label_count.issue_count)
            .sum();
        assert_eq!(counted_issue_count, world_summary.open_issue_count);
    }

    #[test]
    fn every_issue_is_counted_as_open_or_closed() {
        let gitlab_layout: GitlabLayout = example_layout();
        let world: World = example_world(&gitlab_layout);
        let world_summary: WorldSummary = WorldSummary::of(&world, &gitlab_layout);
        assert_eq!(
            world_summary.open_issue_count + world_summary.closed_issue_count,
            world.issues.len()
        );
    }

    #[test]
    fn the_features_are_counted() {
        assert_eq!(example_summary().feature_count, FEATURE_COUNT);
    }
}
