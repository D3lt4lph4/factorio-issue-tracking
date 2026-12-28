use std::ops::RangeInclusive;

use chrono::{DateTime, Duration, Utc};
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::label::Label;

use crate::rules::create_issue_of_line::{NewIssueOfLine, create_issue_of_line};
use crate::rules::starting_world::WorldBeingFilled;
use crate::world::days::days;
use crate::world::random::Random;

const DAYS_IN_STORAGE: RangeInclusive<f64> = 2.0..=25.0;
/// How long an issue stayed at a step it has left, as a share of the expected days of the step (1 for exactly as long).
const STAY_RATIO_AT_LEFT_STEP: RangeInclusive<f64> = 0.5..=1.6;

/// How far apart the stops are that would fall before the start of the history and are all moved to it: enough for
/// their label changes to keep their order.
const GAP_BETWEEN_MOVED_STOPS_IN_SECONDS: i64 = 3;
/// The label of a stop is added after the label of the stop before is removed, and within the gap above.
const LABEL_ADDED_AFTER_REMOVAL_IN_SECONDS: i64 = 1;

/// The way of an issue through the storage and the steps of a line, up to where it is now.
#[derive(Debug, Clone, Copy)]
pub struct Journey {
    pub line_index: usize,
    /// The last step it entered; `None` when it is still in the storage (the line must have one).
    pub last_step_index: Option<usize>,
    /// When it entered that step, or the storage.
    pub last_stop_entered_at: DateTime<Utc>,
    /// Index into the world's features.
    pub feature_index: Option<usize>,
}

/// The storage or a step on the way of an issue.
struct JourneyStop<'a> {
    label: &'a Label,
    /// How long the issue stays; for the last stop, how long it would.
    stay: Duration,
    entered_at: DateTime<Utc>,
}

impl WorldBeingFilled<'_> {
    /// Creates the issue of a journey, with its label changes dated in the past, and returns its id.
    pub fn add_issue_of_journey(&mut self, journey: &Journey) -> i64 {
        let line: &LinePlan = self.gitlab_layout.line_at(journey.line_index);
        let mut journey_stops: Vec<JourneyStop<'_>> =
            stops_of_journey(&mut self.world.random, line, journey);
        date_earlier_stops_backwards(&mut journey_stops);
        move_stops_into_history(&mut journey_stops, self.history_window.starts_at);
        let new_issue_of_line: NewIssueOfLine = NewIssueOfLine {
            line_index: journey.line_index,
            feature_index: journey.feature_index,
            is_assigned: journey.last_step_index.is_some(),
            created_at: journey_stops[0].entered_at,
        };
        let issue_id: i64 =
            create_issue_of_line(&mut self.world, self.gitlab_layout, &new_issue_of_line);
        self.walk_through_stops(issue_id, line, &journey_stops);
        issue_id
    }

    /// Enters each stop in turn: the label of the stop before is removed, that of the stop added.
    fn walk_through_stops(
        &mut self,
        issue_id: i64,
        line: &LinePlan,
        journey_stops: &[JourneyStop],
    ) {
        for (stop_index, journey_stop) in journey_stops.iter().enumerate() {
            if stop_index > 0 {
                let label_before: &Label = journey_stops[stop_index - 1].label;
                self.world
                    .remove_label(issue_id, label_before, journey_stop.entered_at);
            }
            let label_added_at: DateTime<Utc> =
                journey_stop.entered_at + Duration::seconds(LABEL_ADDED_AFTER_REMOVAL_IN_SECONDS);
            match &line.storage {
                Some(storage) if stop_index == 0 => {
                    self.world.put_in_storage(storage, issue_id, label_added_at);
                }
                _ => self
                    .world
                    .add_label(issue_id, journey_stop.label, label_added_at),
            }
        }
    }
}

/// The storage, if the line has one, then the steps up to the last one entered. All are dated as the last one here.
fn stops_of_journey<'a>(
    random: &mut Random,
    line: &'a LinePlan,
    journey: &Journey,
) -> Vec<JourneyStop<'a>> {
    let mut journey_stops: Vec<JourneyStop<'_>> = Vec::new();
    if let Some(storage) = &line.storage {
        journey_stops.push(JourneyStop {
            label: &storage.label,
            stay: days(random.decimal_number_in(DAYS_IN_STORAGE)),
            entered_at: journey.last_stop_entered_at,
        });
    }
    if let Some(last_step_index) = journey.last_step_index {
        for step in &line.steps[..=last_step_index] {
            let stay_ratio: f64 = random.decimal_number_in(STAY_RATIO_AT_LEFT_STEP);
            journey_stops.push(JourneyStop {
                label: &step.label,
                stay: days(step.expected_days * stay_ratio),
                entered_at: journey.last_stop_entered_at,
            });
        }
    }
    assert!(
        !journey_stops.is_empty(),
        "a journey needs a storage or a step"
    );
    journey_stops
}

/// Each stop but the last was entered its own stay before the next one.
fn date_earlier_stops_backwards(journey_stops: &mut [JourneyStop]) {
    for stop_index in (0..journey_stops.len() - 1).rev() {
        let left_at: DateTime<Utc> = journey_stops[stop_index + 1].entered_at;
        let journey_stop: &mut JourneyStop<'_> = &mut journey_stops[stop_index];
        journey_stop.entered_at = left_at - journey_stop.stay;
    }
}

fn move_stops_into_history(journey_stops: &mut [JourneyStop], history_starts_at: DateTime<Utc>) {
    let mut earliest_entered_at: DateTime<Utc> = history_starts_at;
    for journey_stop in journey_stops {
        journey_stop.entered_at = journey_stop.entered_at.max(earliest_entered_at);
        earliest_entered_at += Duration::seconds(GAP_BETWEEN_MOVED_STOPS_IN_SECONDS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gitlab_layout::GitlabLayout;
    use crate::rules::starting_world::history_window::HistoryWindow;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, HISTORY_DAYS, TEST_ADDRESS, empty_world, example_layout,
        example_now,
    };
    use crate::world::World;
    use crate::world::issue::Issue;
    use crate::world::label_change::LabelChange;

    /// A world holding only the issue of one journey on the development line.
    struct WalkedJourney {
        world: World,
        issue_id: i64,
        journey: Journey,
    }

    impl WalkedJourney {
        fn to_test_step(entered_at: DateTime<Utc>) -> Self {
            Self::walk(Journey {
                line_index: DEVELOPMENT_LINE_INDEX,
                last_step_index: Some(TEST_ADDRESS.step_index),
                last_stop_entered_at: entered_at,
                feature_index: None,
            })
        }

        fn to_storage() -> Self {
            Self::walk(Journey {
                line_index: DEVELOPMENT_LINE_INDEX,
                last_step_index: None,
                last_stop_entered_at: yesterday(),
                feature_index: None,
            })
        }

        fn walk(journey: Journey) -> Self {
            let gitlab_layout: GitlabLayout = example_layout();
            let mut world_being_filled: WorldBeingFilled<'_> = WorldBeingFilled {
                world: empty_world(),
                gitlab_layout: &gitlab_layout,
                history_window: HistoryWindow {
                    starts_at: history_starts_at(),
                    ends_at: example_now(),
                },
            };
            let issue_id: i64 = world_being_filled.add_issue_of_journey(&journey);
            Self {
                world: world_being_filled.world,
                issue_id,
                journey,
            }
        }

        fn issue(&self) -> &Issue {
            self.world.issue(self.issue_id)
        }

        fn label_change_instants(&self) -> Vec<DateTime<Utc>> {
            self.world
                .label_changes
                .iter()
                .map(|label_change: &LabelChange| label_change.changed_at)
                .collect()
        }
    }

    /// How long after an issue enters a stop the label of the stop is added.
    fn one_second() -> Duration {
        Duration::seconds(1)
    }

    fn history_starts_at() -> DateTime<Utc> {
        example_now() - Duration::days(HISTORY_DAYS)
    }

    fn before_history() -> DateTime<Utc> {
        history_starts_at() - Duration::days(10)
    }

    fn yesterday() -> DateTime<Utc> {
        example_now() - Duration::days(1)
    }

    #[test]
    fn a_started_issue_carries_the_label_of_its_last_step_only() {
        let walked_journey: WalkedJourney = WalkedJourney::to_test_step(yesterday());
        let line_labels: Vec<&str> = walked_journey
            .issue()
            .labels
            .iter()
            .map(Label::as_str)
            .filter(|label: &&str| label.starts_with("dev::"))
            .collect();
        assert_eq!(line_labels, ["dev::test"]);
    }

    #[test]
    fn a_started_issue_is_assigned_to_one_person() {
        let walked_journey: WalkedJourney = WalkedJourney::to_test_step(yesterday());
        assert_eq!(walked_journey.issue().assignees.len(), 1);
    }

    #[test]
    fn the_label_changes_are_in_the_order_of_time() {
        let walked_journey: WalkedJourney = WalkedJourney::to_test_step(yesterday());
        assert!(walked_journey.label_change_instants().is_sorted());
    }

    #[test]
    fn the_label_of_the_last_step_is_added_one_second_after_the_step_is_entered() {
        let walked_journey: WalkedJourney = WalkedJourney::to_test_step(yesterday());
        assert_eq!(
            walked_journey
                .world
                .label_added_at(walked_journey.issue_id, &Label::from("dev::test")),
            walked_journey.journey.last_stop_entered_at + one_second()
        );
    }

    #[test]
    fn a_journey_older_than_the_history_begins_at_the_start_of_the_history() {
        let walked_journey: WalkedJourney = WalkedJourney::to_test_step(before_history());
        assert_eq!(
            walked_journey.label_change_instants()[0],
            history_starts_at()
        );
    }

    #[test]
    fn the_label_changes_of_a_journey_older_than_the_history_stay_in_their_order() {
        let walked_journey: WalkedJourney = WalkedJourney::to_test_step(before_history());
        assert!(walked_journey.label_change_instants().is_sorted());
    }

    #[test]
    fn an_issue_still_in_storage_carries_no_step_label() {
        let walked_journey: WalkedJourney = WalkedJourney::to_storage();
        let labels_beside_priority: Vec<&str> = walked_journey
            .issue()
            .labels
            .iter()
            .map(Label::as_str)
            .filter(|label: &&str| !label.starts_with("priority::"))
            .collect();
        assert_eq!(labels_beside_priority, ["cat::dev", "dev::backlog"]);
    }

    #[test]
    fn an_issue_still_in_storage_is_assigned_to_nobody() {
        assert!(WalkedJourney::to_storage().issue().assignees.is_empty());
    }
}
