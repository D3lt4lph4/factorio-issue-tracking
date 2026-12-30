//! What the routes send to the page: one `...Json` type for each type of the domain that is sent, with its TypeScript
//! name, built from the domain type taken apart whole; and under `refusal/`, why a request was refused. It must not
//! contain a rule or a calculation.

pub mod floor_configuration_part_json;
pub mod floor_plan_json;
pub mod floor_snapshot_json;
pub mod placed_fault_json;
pub mod refusal;
pub mod sync_status_json;
