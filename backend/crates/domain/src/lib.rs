//! The vocabulary of the issue factory (line, step, work item, feature, ...) as plain types.
//! It must not contain I/O, parsing of files, database code or calculations.

pub mod check;
pub mod client;
pub mod factory;
pub mod factory_flow;
pub mod feature;
pub mod feature_membership;
pub mod feature_source;
pub mod floor_configuration;
pub mod gitlab_scope;
pub mod gitlab_scope_part;
pub mod iteration;
pub mod label;
pub mod label_change;
pub mod line;
pub mod merge_request;
pub mod step;
pub mod storage;
pub mod sync_run;
pub mod sync_status;
pub mod synced_floor;
pub mod synced_work_item;
pub mod work_item;
pub mod zone;
