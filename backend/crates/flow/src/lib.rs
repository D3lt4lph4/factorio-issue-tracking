//! Pure calculations on the domain types: where each work item is on the floor, belts, stations and storages, time in step,
//! warnings, deadline statuses, feature progress and releases, assembled into one floor snapshot.
//! It must not contain I/O of any kind (no database, network or clock: the current time is a parameter) and may depend on `factory-domain` only.

mod chosen_main_label;
mod client_of;
mod compiled_checks;
mod feature_progress;
mod floor_snapshot;
mod label_added_at;
mod line_floor;
mod line_holding_work_item;
mod line_that_held_closed_work_item;
mod next_step;
mod no_line_reason;
mod ore_patches;
mod path_below;
mod positioned_floor;
mod positioned_work_item;
mod released;
mod snapshot_period;
mod step_address;
mod stray_work_item;
mod work_item_position;
mod work_item_state;
mod work_item_with_history;
mod working_days;

#[cfg(test)]
mod test_fixtures;
#[cfg(test)]
mod test_model_answers;

pub use feature_progress::{FeatureProgress, StuckAt};
pub use floor_snapshot::{FloorSnapshot, floor_snapshot};
pub use line_floor::LineFloor;
pub use line_floor::exit_count::ExitCount;
pub use line_floor::floor_work_item::{FloorWorkItem, WorkItemMergeRequest};
pub use line_floor::silo::{Rocket, RocketWorkItem, Silo};
pub use line_floor::station_floor::StationFloor;
pub use line_floor::station_state::{BeltState, StationState};
pub use line_floor::storage_floor::{StorageFloor, StoredWorkItem};
pub use line_floor::work_item_age::AgeTone;
pub use line_floor::work_item_deadline_status::WorkItemDeadlineStatus;
pub use line_floor::work_item_place::WorkItemPlace;
pub use line_floor::work_item_warnings::WorkItemWarning;
pub use no_line_reason::NoLineReason;
pub use ore_patches::OrePatch;
pub use ore_patches::ore_work_item::OreWorkItem;
pub use snapshot_period::SnapshotPeriod;
pub use stray_work_item::StrayWorkItem;
