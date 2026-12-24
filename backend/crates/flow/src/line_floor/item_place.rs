//! Which items at a step are in work in the station and which wait on the belt before it.

use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ItemPlace {
    InWork,
    Waiting,
}

/// The items of a station with their place: the oldest entry first (then by work item id), the first `places` in work.
/// `entered_at_and_id` gives when an item entered the step, and its work item id.
pub fn items_with_place<T>(
    mut items: Vec<T>,
    entered_at_and_id: impl Fn(&T) -> (DateTime<Utc>, i64),
    places: u32,
) -> Vec<(T, ItemPlace)> {
    items.sort_by_key(|item| entered_at_and_id(item));
    items
        .into_iter()
        .enumerate()
        .map(|(item_index, item)| {
            let item_place = if item_index < places as usize {
                ItemPlace::InWork
            } else {
                ItemPlace::Waiting
            };
            (item, item_place)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::december;

    #[test]
    fn oldest_are_in_work_and_the_rest_wait() {
        let items = vec![(3, december(10)), (1, december(8)), (2, december(9))];
        let placed = items_with_place(items, |(id, entered)| (*entered, *id), 2);
        let summary: Vec<(i64, ItemPlace)> = placed
            .iter()
            .map(|((id, _), place)| (*id, *place))
            .collect();
        assert_eq!(
            summary,
            vec![
                (1, ItemPlace::InWork),
                (2, ItemPlace::InWork),
                (3, ItemPlace::Waiting)
            ]
        );
    }

    #[test]
    fn same_entry_time_is_ordered_by_id() {
        let items = vec![(5, december(8)), (4, december(8))];
        let placed = items_with_place(items, |(id, entered)| (*entered, *id), 1);
        assert_eq!(placed[0], ((4, december(8)), ItemPlace::InWork));
        assert_eq!(placed[1], ((5, december(8)), ItemPlace::Waiting));
    }

    #[test]
    fn empty_station() {
        let placed = items_with_place(
            Vec::<(i64, DateTime<Utc>)>::new(),
            |(id, entered)| (*entered, *id),
            2,
        );
        assert!(placed.is_empty());
    }
}
