//! The state of a station (bottleneck, blocked, starved, running) and whether the belt before it moves.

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
    /// The station holds no item.
    Starved,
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
pub fn station_state(load: Load, next: Option<Load>) -> StationState {
    if load.is_bottleneck() {
        StationState::Bottleneck
    } else if load.held > 0 && next.is_some_and(|next| next.is_bottleneck()) {
        StationState::Blocked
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
        assert_eq!(station_state(load(4, 2), None), StationState::Bottleneck);
        assert_eq!(station_state(load(7, 2), None), StationState::Bottleneck);
    }

    #[test]
    fn some_waiting_but_fewer_than_places_is_running() {
        assert_eq!(station_state(load(5, 4), None), StationState::Running);
    }

    #[test]
    fn full_without_waiting_is_running() {
        assert_eq!(station_state(load(2, 2), None), StationState::Running);
    }

    #[test]
    fn feeding_a_bottleneck_is_blocked() {
        assert_eq!(
            station_state(load(1, 2), Some(load(4, 2))),
            StationState::Blocked
        );
    }

    #[test]
    fn bottleneck_wins_over_blocked() {
        assert_eq!(
            station_state(load(4, 2), Some(load(4, 2))),
            StationState::Bottleneck
        );
    }

    #[test]
    fn empty_station_is_starved_even_before_a_bottleneck() {
        assert_eq!(
            station_state(load(0, 2), Some(load(4, 2))),
            StationState::Starved
        );
        assert_eq!(station_state(load(0, 2), None), StationState::Starved);
    }

    #[test]
    fn belt_stops_before_a_bottleneck_only() {
        assert_eq!(belt_state(StationState::Bottleneck), BeltState::Stopped);
        assert_eq!(belt_state(StationState::Blocked), BeltState::Moving);
        assert_eq!(belt_state(StationState::Starved), BeltState::Moving);
        assert_eq!(belt_state(StationState::Running), BeltState::Moving);
    }
}
