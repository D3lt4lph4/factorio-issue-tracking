//! Pure calculations on the domain types: where each work item is on the floor, belts, stations and storages, time in step,
//! warnings, schedules, feature progress and releases, assembled into one floor snapshot.
//! It must not contain I/O of any kind (no database, network or clock: the current time is a parameter) and may depend on `factory-domain` only.

mod client_of;
mod compiled_checks;
mod feature_progress;
mod floor_snapshot;
mod item_position;
mod label_added_at;
mod last_step;
mod line_floor;
mod line_labels;
mod line_taking_work_item;
mod next_step;
mod ore_patches;
mod path_below;
mod positioned_factory;
mod positioned_work_item;
mod released;
mod snapshot_period;
mod spilled;
mod step_address;
mod stray_item;
mod work_item_state;
mod work_item_with_history;
mod working_days;

#[cfg(test)]
mod floor_snapshot_fixtures;
#[cfg(test)]
mod test_fixtures;

pub use feature_progress::{FeatureProgress, StuckAt};
pub use floor_snapshot::{FloorSnapshot, floor_snapshot};
pub use line_floor::LineFloor;
pub use line_floor::exit_count::ExitCount;
pub use line_floor::floor_item::{FloorItem, ItemMergeRequest};
pub use line_floor::item_age::AgeTone;
pub use line_floor::item_place::ItemPlace;
pub use line_floor::item_schedule::ItemSchedule;
pub use line_floor::item_warnings::ItemWarning;
pub use line_floor::silo::{Rocket, RocketItem, Silo};
pub use line_floor::station_floor::StationFloor;
pub use line_floor::station_state::{BeltState, StationState};
pub use line_floor::storage_floor::{StorageFloor, StoredItem};
pub use ore_patches::OrePatch;
pub use snapshot_period::SnapshotPeriod;
pub use stray_item::StrayItem;
