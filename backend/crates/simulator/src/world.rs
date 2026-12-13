//! The state of the simulated GitLab: issues, their label changes, merge requests and features, with the small operations that change them.

pub mod duration_in_days;
pub mod issue_changes;
pub mod issue_features;
pub mod issue_position;
pub mod issue_schedule;
pub mod issue_title;
pub mod random;
pub mod simulated_feature;
pub mod simulated_issue;
pub mod simulated_label_change;
pub mod simulated_merge_request;
pub mod simulated_setup;
pub mod simulated_users;
pub mod task_identifier_shape;
pub mod world_state;
