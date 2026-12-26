//! The state of a station (bottleneck, blocked, idle, starved, running) and whether the belt before it moves.

use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::station_load::StationLoad;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StationState {
    /// Items wait on the belt and at least as many wait as the station has places.
    Bottleneck,
    /// The station holds items but the next station is a bottleneck.
    Blocked,
    /// The station holds no item and nothing waits for it: not even in the storage before it.
    Starved,
    /// The station holds no item while the storage before it holds some that nobody has started.
    Idle,
    Running,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BeltState {
    Moving,
    /// The station the belt leads into is a bottleneck.
    Stopped,
}

/// `next_station_load` is that of the station the items go to after this one, if there is one;
/// `stored_work_item_count` is how many wait in a storage just before this station.
pub fn station_state(
    station_load: StationLoad,
    next_station_load: Option<StationLoad>,
    stored_work_item_count: usize,
) -> StationState {
    let is_empty: bool = station_load.held_work_item_count == 0;
    let is_next_a_bottleneck: bool =
        next_station_load.is_some_and(|next_station_load| next_station_load.is_bottleneck());
    if station_load.is_bottleneck() {
        StationState::Bottleneck
    } else if !is_empty && is_next_a_bottleneck {
        // Only the next station can block: a storage in between has no places, it can always take more.
        StationState::Blocked
    } else if is_empty && stored_work_item_count > 0 {
        // Work is there to start and nobody started it. Stored items are no queue: they never make a bottleneck.
        StationState::Idle
    } else if is_empty {
        StationState::Starved
    } else {
        StationState::Running
    }
}

/// The belt before a station.
pub fn belt_state(station_state: StationState) -> BeltState {
    if station_state == StationState::Bottleneck {
        BeltState::Stopped
    } else {
        BeltState::Moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A station of two places holding that many work items.
    fn two_places_holding(held_work_item_count: usize) -> StationLoad {
        StationLoad {
            held_work_item_count,
            places: 2,
        }
    }

    /// The state of a station with no station after it nor storage before it.
    fn state_alone(station_load: StationLoad) -> StationState {
        station_state(station_load, None, 0)
    }

    #[test]
    fn a_station_is_a_bottleneck_when_as_many_work_items_wait_as_it_has_places() {
        assert_eq!(state_alone(two_places_holding(4)), StationState::Bottleneck);
        assert_eq!(state_alone(two_places_holding(7)), StationState::Bottleneck);
    }

    #[test]
    fn a_station_with_fewer_work_items_waiting_than_places_is_running() {
        let station_load_five_on_four: StationLoad = StationLoad {
            held_work_item_count: 5,
            places: 4,
        };
        assert_eq!(
            state_alone(station_load_five_on_four),
            StationState::Running
        );
    }

    #[test]
    fn a_full_station_without_waiting_work_items_is_running() {
        assert_eq!(state_alone(two_places_holding(2)), StationState::Running);
    }

    #[test]
    fn a_station_feeding_a_bottleneck_is_blocked() {
        let bottleneck: StationLoad = two_places_holding(4);
        assert_eq!(
            station_state(two_places_holding(1), Some(bottleneck), 0),
            StationState::Blocked
        );
    }

    #[test]
    fn a_bottleneck_feeding_a_bottleneck_is_not_blocked() {
        let bottleneck: StationLoad = two_places_holding(4);
        assert_eq!(
            station_state(bottleneck, Some(bottleneck), 0),
            StationState::Bottleneck
        );
    }

    #[test]
    fn an_empty_station_is_starved_even_before_a_bottleneck() {
        let bottleneck: StationLoad = two_places_holding(4);
        assert_eq!(
            station_state(two_places_holding(0), Some(bottleneck), 0),
            StationState::Starved
        );
        assert_eq!(state_alone(two_places_holding(0)), StationState::Starved);
    }

    #[test]
    fn an_empty_station_with_stored_work_items_before_it_is_idle() {
        let stored_work_item_count: usize = 3;
        assert_eq!(
            station_state(two_places_holding(0), None, stored_work_item_count),
            StationState::Idle
        );
        let bottleneck: StationLoad = two_places_holding(4);
        assert_eq!(
            station_state(
                two_places_holding(0),
                Some(bottleneck),
                stored_work_item_count
            ),
            StationState::Idle
        );
    }

    #[test]
    fn stored_work_items_never_make_a_station_a_bottleneck() {
        let stored_work_item_count: usize = 300;
        for held_work_item_count in [1, 2] {
            assert_eq!(
                station_state(
                    two_places_holding(held_work_item_count),
                    None,
                    stored_work_item_count
                ),
                StationState::Running
            );
        }
    }

    #[test]
    fn the_belt_stops_before_a_bottleneck_only() {
        assert_eq!(belt_state(StationState::Bottleneck), BeltState::Stopped);
        for station_state in [
            StationState::Blocked,
            StationState::Starved,
            StationState::Idle,
            StationState::Running,
        ] {
            assert_eq!(belt_state(station_state), BeltState::Moving);
        }
    }
}
