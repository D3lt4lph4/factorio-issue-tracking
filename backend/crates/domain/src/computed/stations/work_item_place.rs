//! Which items at a step are in work in the station and which wait on the belt before it.

use serde::Serialize;
use ts_rs::TS;

use crate::computed::stations::work_item_at_step::WorkItemAtStep;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WorkItemPlace {
    InWork,
    Waiting,
}

/// The work items of a station with their place: the oldest entry first (then by id), the first `place_count` in work.
pub fn work_items_with_place(
    mut work_items_at_step: Vec<WorkItemAtStep>,
    place_count: u32,
) -> Vec<(WorkItemAtStep, WorkItemPlace)> {
    work_items_at_step.sort_by_key(|work_item_at_step: &WorkItemAtStep<'_>| {
        let work_item_id: i64 = work_item_at_step.work_item_with_history.work_item.id;
        (work_item_at_step.entered_at, work_item_id)
    });
    work_items_at_step
        .into_iter()
        .enumerate()
        .map(
            |(arrival_index, work_item_at_step): (usize, WorkItemAtStep<'_>)| {
                let work_item_place: WorkItemPlace = if arrival_index < place_count as usize {
                    WorkItemPlace::InWork
                } else {
                    WorkItemPlace::Waiting
                };
                (work_item_at_step, work_item_place)
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
    use crate::test_fixtures::*;
    use chrono::{DateTime, Utc};

    /// A work item by its id, and when it entered the station.
    type Arrival = (i64, DateTime<Utc>);

    /// The ids and places at a station with that many places.
    fn places_of(arrivals: &[Arrival], place_count: u32) -> Vec<(i64, WorkItemPlace)> {
        let work_items: Vec<WorkItem> = arrivals
            .iter()
            .map(|&(work_item_id, _): &(i64, DateTime<Utc>)| work_item(work_item_id))
            .collect();
        let work_items_with_history: Vec<WorkItemWithHistory<'_>> =
            work_items.iter().map(without_history).collect();
        let work_items_at_step: Vec<WorkItemAtStep<'_>> = work_items_with_history
            .iter()
            .zip(arrivals)
            .map(
                |(work_item_with_history, &(_, entered_at)): (
                    &WorkItemWithHistory<'_>,
                    &(i64, DateTime<Utc>),
                )| { at_first_step(work_item_with_history, entered_at) },
            )
            .collect();
        work_items_with_place(work_items_at_step, place_count)
            .into_iter()
            .map(
                |(work_item_at_step, work_item_place): (WorkItemAtStep<'_>, WorkItemPlace)| {
                    let work_item: &WorkItem = work_item_at_step.work_item_with_history.work_item;
                    (work_item.id, work_item_place)
                },
            )
            .collect()
    }

    #[test]
    fn the_oldest_entries_are_in_work_while_the_others_wait() {
        const FIRST_ID: i64 = 1;
        const SECOND_ID: i64 = 2;
        const THIRD_ID: i64 = 3;

        let arrivals: [Arrival; 3] = [
            (THIRD_ID, december(10)),
            (FIRST_ID, december(8)),
            (SECOND_ID, december(9)),
        ];
        let place_count: u32 = 2;
        assert_eq!(
            places_of(&arrivals, place_count),
            vec![
                (FIRST_ID, WorkItemPlace::InWork),
                (SECOND_ID, WorkItemPlace::InWork),
                (THIRD_ID, WorkItemPlace::Waiting)
            ]
        );
    }

    #[test]
    fn work_items_that_entered_at_the_same_instant_are_ordered_by_id() {
        const LOWER_ID: i64 = 4;
        const HIGHER_ID: i64 = 5;

        let same_instant: DateTime<Utc> = december(8);
        let place_count: u32 = 1;
        assert_eq!(
            places_of(
                &[(HIGHER_ID, same_instant), (LOWER_ID, same_instant)],
                place_count
            ),
            vec![
                (LOWER_ID, WorkItemPlace::InWork),
                (HIGHER_ID, WorkItemPlace::Waiting)
            ]
        );
    }

    #[test]
    fn a_station_without_work_items_places_none() {
        let place_count: u32 = 2;
        assert!(places_of(&[], place_count).is_empty());
    }
}
