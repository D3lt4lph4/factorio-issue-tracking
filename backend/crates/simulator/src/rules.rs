//! The simulation rules, as functions over the world: building the starting state and advancing it by one step. None reads a clock or does I/O.

pub mod advance;
pub mod backdated_journey;
pub mod finish_last_steps;
pub mod leave_by_exit;
pub mod merge_open_merge_requests;
pub mod move_chance;
pub mod move_items_forward;
pub mod move_to_step;
pub mod new_requirements_arrive;
pub mod open_merge_request;
pub mod place_new_item;
pub mod pull_from_storage;
pub mod seed_closed_items;
pub mod seed_merge_requests;
pub mod seed_oddities;
pub mod seed_spread_items;
pub mod seed_started_items;
pub mod seed_stored_items;
pub mod spawn_fed_items;
pub mod starting_world;
pub mod storage_priority;
pub mod summarize_world;
