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

/// Orders the items oldest entry first (then by work item id) and puts the first `places` in work.
/// `entry` gives each item's entry time and work item id.
pub fn station_load<T>(
    mut items: Vec<T>,
    entry: impl Fn(&T) -> (DateTime<Utc>, i64),
    places: u32,
) -> Vec<(T, ItemPlace)> {
    items.sort_by_key(|item| entry(item));
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let place = if index < places as usize {
                ItemPlace::InWork
            } else {
                ItemPlace::Waiting
            };
            (item, place)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::at;

    #[test]
    fn oldest_are_in_work_and_the_rest_wait() {
        let items = vec![(3, at(10, 0)), (1, at(8, 0)), (2, at(9, 0))];
        let placed = station_load(items, |(id, entered)| (*entered, *id), 2);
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
        let items = vec![(5, at(8, 0)), (4, at(8, 0))];
        let placed = station_load(items, |(id, entered)| (*entered, *id), 1);
        assert_eq!(placed[0], ((4, at(8, 0)), ItemPlace::InWork));
        assert_eq!(placed[1], ((5, at(8, 0)), ItemPlace::Waiting));
    }

    #[test]
    fn empty_station() {
        let placed = station_load(
            Vec::<(i64, DateTime<Utc>)>::new(),
            |(id, entered)| (*entered, *id),
            2,
        );
        assert!(placed.is_empty());
    }
}
