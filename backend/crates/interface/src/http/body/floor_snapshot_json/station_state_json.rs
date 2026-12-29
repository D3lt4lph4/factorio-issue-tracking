use factory_domain::computed::stations::station_state::{BeltState, StationState};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "StationState")]
pub enum StationStateJson {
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

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "BeltState")]
pub enum BeltStateJson {
    Moving,
    /// The station the belt leads into is a bottleneck.
    Stopped,
}

impl From<StationState> for StationStateJson {
    fn from(station_state: StationState) -> Self {
        match station_state {
            StationState::Bottleneck => Self::Bottleneck,
            StationState::Blocked => Self::Blocked,
            StationState::Starved => Self::Starved,
            StationState::Idle => Self::Idle,
            StationState::Running => Self::Running,
        }
    }
}

impl From<BeltState> for BeltStateJson {
    fn from(belt_state: BeltState) -> Self {
        match belt_state {
            BeltState::Moving => Self::Moving,
            BeltState::Stopped => Self::Stopped,
        }
    }
}
