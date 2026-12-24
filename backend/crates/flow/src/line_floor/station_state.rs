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
    let is_empty = station_load.held_work_item_count == 0;
    let is_next_a_bottleneck =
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

    fn load(held_work_item_count: usize, places: u32) -> StationLoad {
        StationLoad {
            held_work_item_count,
            places,
        }
    }

    #[test]
    fn bottleneck_when_as_many_wait_as_there_are_places() {
        assert_eq!(station_state(load(4, 2), None, 0), StationState::Bottleneck);
        assert_eq!(station_state(load(7, 2), None, 0), StationState::Bottleneck);
    }

    #[test]
    fn some_waiting_but_fewer_than_places_is_running() {
        assert_eq!(station_state(load(5, 4), None, 0), StationState::Running);
    }

    #[test]
    fn full_without_waiting_is_running() {
        assert_eq!(station_state(load(2, 2), None, 0), StationState::Running);
    }

    #[test]
    fn feeding_a_bottleneck_is_blocked() {
        assert_eq!(
            station_state(load(1, 2), Some(load(4, 2)), 0),
            StationState::Blocked
        );
    }

    #[test]
    fn bottleneck_wins_over_blocked() {
        assert_eq!(
            station_state(load(4, 2), Some(load(4, 2)), 0),
            StationState::Bottleneck
        );
    }

    #[test]
    fn empty_station_is_starved_even_before_a_bottleneck() {
        assert_eq!(
            station_state(load(0, 2), Some(load(4, 2)), 0),
            StationState::Starved
        );
        assert_eq!(station_state(load(0, 2), None, 0), StationState::Starved);
    }

    #[test]
    fn empty_station_with_stored_items_before_it_is_idle() {
        assert_eq!(station_state(load(0, 2), None, 3), StationState::Idle);
        assert_eq!(
            station_state(load(0, 2), Some(load(4, 2)), 3),
            StationState::Idle
        );
    }

    #[test]
    fn stored_items_never_make_a_station_a_bottleneck() {
        assert_eq!(station_state(load(1, 2), None, 300), StationState::Running);
        assert_eq!(station_state(load(2, 2), None, 300), StationState::Running);
    }

    #[test]
    fn belt_stops_before_a_bottleneck_only() {
        assert_eq!(belt_state(StationState::Bottleneck), BeltState::Stopped);
        assert_eq!(belt_state(StationState::Blocked), BeltState::Moving);
        assert_eq!(belt_state(StationState::Starved), BeltState::Moving);
        assert_eq!(belt_state(StationState::Idle), BeltState::Moving);
        assert_eq!(belt_state(StationState::Running), BeltState::Moving);
    }
}
