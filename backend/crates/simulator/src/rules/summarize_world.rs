use serde::Serialize;

use crate::world::issue_position::{IssuePosition, position_of};
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// What `GET /simulator` answers: the open items by line, step and storage.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorldSummary {
    pub advance_count: u32,
    pub open_items: usize,
    pub closed_items: usize,
    pub features: usize,
    pub lines: Vec<LineSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LineSummary {
    pub key: String,
    pub storage: Option<PlaceSummary>,
    pub steps: Vec<PlaceSummary>,
    /// Items carrying the exit label, open or closed.
    pub exits: Vec<PlaceSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceSummary {
    pub label: String,
    pub items: usize,
}

pub fn summarize_world(world: &World, setup: &SimulatedSetup) -> WorldSummary {
    let positions: Vec<(bool, IssuePosition)> = world
        .issues
        .iter()
        .map(|issue| (issue.closed, position_of(setup, issue)))
        .collect();
    let count = |wanted: IssuePosition, open_only: bool| {
        positions
            .iter()
            .filter(|(closed, position)| *position == wanted && !(open_only && *closed))
            .count()
    };
    let lines = setup
        .factory
        .lines
        .iter()
        .enumerate()
        .map(|(line, config)| LineSummary {
            key: config.key.clone(),
            storage: config.storage.as_ref().map(|storage| PlaceSummary {
                label: storage.label.clone(),
                items: count(IssuePosition::Storage { line }, true),
            }),
            steps: config
                .steps
                .iter()
                .enumerate()
                .map(|(step, config)| PlaceSummary {
                    label: config.label.clone(),
                    items: count(IssuePosition::Step { line, step }, true),
                })
                .collect(),
            exits: config
                .exits
                .iter()
                .enumerate()
                .map(|(exit, config)| PlaceSummary {
                    label: config.label.clone(),
                    items: count(IssuePosition::Exit { line, exit }, false),
                })
                .collect(),
        })
        .collect();
    let closed_items = world.issues.iter().filter(|issue| issue.closed).count();
    WorldSummary {
        advance_count: world.advance_count,
        open_items: world.issues.len() - closed_items,
        closed_items,
        features: world.features.len(),
        lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT, example_setup, example_world};

    #[test]
    fn the_summary_counts_open_items_by_place() {
        let setup = example_setup();
        let world = example_world(&setup);
        let summary = summarize_world(&world, &setup);
        assert_eq!(summary.lines.len(), 4);
        assert_eq!(
            summary.lines[DEVELOPMENT].storage.as_ref().unwrap().items,
            300
        );
        assert_eq!(
            summary.open_items + summary.closed_items,
            world.issues.len()
        );
        let on_places: usize = summary
            .lines
            .iter()
            .map(|line| {
                line.steps.iter().map(|s| s.items).sum::<usize>()
                    + line.storage.as_ref().map_or(0, |s| s.items)
            })
            .sum();
        assert_eq!(on_places, summary.open_items);
        assert_eq!(summary.features, 6);
    }
}
