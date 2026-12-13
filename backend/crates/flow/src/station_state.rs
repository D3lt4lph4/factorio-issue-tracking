//! The state of a station (bottleneck, blocked, idle, starved, running) and whether the belt before it moves.
//!
//! Storage (items not started yet) is not a queue: stored items never make a station a bottleneck. An empty first station
//! of a line whose storage holds items is `Idle` (work is there to start, nobody started it), not `Starved` (nothing comes in).
//! Blocked follows `next_step` as before: the last station of a line that feeds another is blocked only when the fed line's
//! first station is a bottleneck. The fed line's storage never blocks it: it has no places, so it can always take more
//! (a storage beyond its capacity overflows, which the storage itself shows).

use serde::Serialize;
use ts_rs::TS;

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

/// How many items a station holds (in work and waiting) and how many places it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Load {
    pub held: usize,
    pub places: u32,
}

impl Load {
    pub fn waiting(&self) -> usize {
        self.held.saturating_sub(self.places as usize)
    }

    pub fn is_bottleneck(&self) -> bool {
        let waiting = self.waiting();
        waiting > 0 && waiting >= self.places as usize
    }
}

/// `next` is the load of the next station (see `next_step`), if there is one.
/// `stored_before` is how many items the storage before this station holds: those of the line's storage for its first station, else 0.
pub fn station_state(load: Load, next: Option<Load>, stored_before: usize) -> StationState {
    if load.is_bottleneck() {
        StationState::Bottleneck
    } else if load.held > 0 && next.is_some_and(|next| next.is_bottleneck()) {
        StationState::Blocked
    } else if load.held == 0 && stored_before > 0 {
        StationState::Idle
    } else if load.held == 0 {
        StationState::Starved
    } else {
        StationState::Running
    }
}

/// The belt before a station.
pub fn belt_state(station: StationState) -> BeltState {
    if station == StationState::Bottleneck {
        BeltState::Stopped
    } else {
        BeltState::Moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(held: usize, places: u32) -> Load {
        Load { held, places }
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
