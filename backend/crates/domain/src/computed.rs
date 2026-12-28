//! What is made from what is kept: one module per file of `model/tla/computed/`.
//! Every calculation is pure: the current time is a parameter.

pub mod age_of_work_item;
pub mod checks_of_configuration;
pub mod copying_from_gitlab;
pub mod deadline_of_work_item;
pub(crate) mod declared_rules_on_texts;
pub mod floor_plan;
pub mod line_of_work_item;
pub mod ore_patches;
pub mod place_of_work_item;
pub mod progress_of_features;
pub mod rockets_of_line;
pub mod served_floor;
pub mod stations;
pub mod stored_work_items;
pub mod synced_floor;
pub mod warnings_of_work_item;
pub(crate) mod working_time;
