//! What is copied from GitLab, one file per table, with what saves and loads several of them together.

pub(crate) mod copy_of_gitlab_transaction;
pub mod feature;
mod feature_membership;
pub mod gitlab_scope_part;
mod grouped_per_work_item;
mod label_change;
mod merge_request;
pub mod synced_work_item;
pub mod work_item;
