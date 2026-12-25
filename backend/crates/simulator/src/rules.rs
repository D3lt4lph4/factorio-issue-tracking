//! The simulation rules, as functions over the world: building the starting state and advancing it by one step.

pub mod advance_world;
pub mod starting_world;

mod close_through_exit;
mod create_issue_of_line;
mod merge_open_merge_requests;
mod open_merge_request;
mod put_in_storage;
mod random_feature_index;
mod storage_priority;
