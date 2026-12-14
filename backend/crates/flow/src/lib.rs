//! Pure calculations on the domain types: where each work item is on the floor, belts, stations and storages, time in step,
//! warnings, schedules, feature progress and releases, assembled into one floor snapshot.
//! It must not contain I/O of any kind (no database, network or clock: the current time is a parameter) and may depend on `factory-domain` only.

mod compiled_checks;
mod exit_count;
mod feature_progress;
mod floor_snapshot;
mod item_age;
mod item_position;
mod item_priority;
mod item_schedule;
mod item_warnings;
mod missing_category;
mod next_step;
mod ore_patches;
mod released;
mod silo;
mod spilled;
mod station_load;
mod station_state;
mod step_at;
mod storage_floor;
mod stray_item;
mod time_in_step;
mod working_days;

#[cfg(test)]
mod test_fixtures;

pub use exit_count::ExitCount;
pub use feature_progress::{FeatureProgress, StuckAt};
pub use floor_snapshot::{
    FloorInput, FloorItem, FloorSnapshot, ItemMergeRequest, LineFloor, StationFloor, floor_snapshot,
};
pub use item_age::AgeTone;
pub use item_schedule::ItemSchedule;
pub use item_warnings::ItemWarning;
pub use ore_patches::OrePatch;
pub use silo::{Rocket, RocketItem, Silo};
pub use station_load::ItemPlace;
pub use station_state::{BeltState, StationState};
pub use storage_floor::{StorageFloor, StoredItem};
pub use stray_item::StrayItem;
