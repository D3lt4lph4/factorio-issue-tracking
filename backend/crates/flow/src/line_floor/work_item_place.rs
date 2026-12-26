//! Which items at a step are in work in the station and which wait on the belt before it.

use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::work_item_at_step::WorkItemAtStep;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WorkItemPlace {
    InWork,
    Waiting,
}

/// The work items of a station with their place: the oldest entry first (then by id), the first `places` in work.
pub fn work_items_with_place(
    mut work_items_at_step: Vec<WorkItemAtStep>,
    places: u32,
) -> Vec<(WorkItemAtStep, WorkItemPlace)> {
    work_items_at_step.sort_by_key(|work_item_at_step| {
        let work_item_id: i64 = work_item_at_step.work_item_with_history.work_item.id;
        (work_item_at_step.entered_at, work_item_id)
    });
    work_items_at_step
        .into_iter()
        .enumerate()
        .map(|(arrival_index, work_item_at_step)| {
            let work_item_place: WorkItemPlace = if arrival_index < places as usize {
                WorkItemPlace::InWork
            } else {
                WorkItemPlace::Waiting
            };
            (work_item_at_step, work_item_place)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::step_address::StepAddress;
    use crate::test_fixtures::*;
    use crate::work_item_with_history::WorkItemWithHistory;
    use chrono::{DateTime, Utc};
    use factory_domain::work_item::WorkItem;

    /// The ids and places at a station with that many places, of work items given by their id and when they entered it.
    fn places_of(
        work_item_ids_and_arrivals: &[(i64, DateTime<Utc>)],
        places: u32,
    ) -> Vec<(i64, WorkItemPlace)> {
        let work_items: Vec<WorkItem> = work_item_ids_and_arrivals
            .iter()
            .map(|&(work_item_id, _)| work_item(work_item_id))
            .collect();
        let work_items_with_history: Vec<WorkItemWithHistory<'_>> =
            work_items.iter().map(without_history).collect();
        let work_items_at_step: Vec<WorkItemAtStep<'_>> = work_items_with_history
            .iter()
            .zip(work_item_ids_and_arrivals)
            .map(
                |(work_item_with_history, &(_, entered_at))| WorkItemAtStep {
                    work_item_with_history,
                    step_address: StepAddress {
                        line_index: 0,
                        step_index: 0,
                    },
                    entered_at,
                    several_steps: false,
                },
            )
            .collect();
        work_items_with_place(work_items_at_step, places)
            .into_iter()
            .map(|(work_item_at_step, work_item_place)| {
                let work_item: &WorkItem = work_item_at_step.work_item_with_history.work_item;
                (work_item.id, work_item_place)
            })
            .collect()
    }

    #[test]
    fn the_oldest_entries_are_in_work_while_the_others_wait() {
        assert_eq!(
            places_of(&[(3, december(10)), (1, december(8)), (2, december(9))], 2),
            vec![
                (1, WorkItemPlace::InWork),
                (2, WorkItemPlace::InWork),
                (3, WorkItemPlace::Waiting)
            ]
        );
    }

    #[test]
    fn work_items_that_entered_at_the_same_instant_are_ordered_by_id() {
        assert_eq!(
            places_of(&[(5, december(8)), (4, december(8))], 1),
            vec![(4, WorkItemPlace::InWork), (5, WorkItemPlace::Waiting)]
        );
    }

    #[test]
    fn a_station_without_work_items_places_none() {
        assert!(places_of(&[], 2).is_empty());
    }
}
