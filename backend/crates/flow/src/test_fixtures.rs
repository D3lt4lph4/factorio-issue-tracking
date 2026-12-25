//! Builders of small factories, work items and what a sync read about them, and the floor snapshots made from them, for the
//! unit tests. Every builder starts from the plainest case; chained calls name what differs from it.

mod test_check;
mod test_client;
mod test_factories;
mod test_feature;
mod test_floor_snapshot;
mod test_instants;
mod test_label_change;
mod test_line;
mod test_merge_request;
mod test_step;
mod test_work_item;

pub use test_check::{CheckBuilder, check};
pub use test_client::{ClientBuilder, client};
pub use test_factories::{
    bugs_dev_and_support_factory, factory, factory_with_categories, factory_with_parked_tanks,
    spec_and_dev_factory, support_belts_factory,
};
pub use test_feature::{FeatureBuilder, feature};
pub use test_floor_snapshot::{
    floor_snapshot_of, positioned_factory, spilled_work_item_ids, synced_work_items, work_item_ids,
};
pub use test_instants::{december, december_noon, everything_until};
pub use test_label_change::added;
pub use test_line::{LineBuilder, line};
pub use test_merge_request::{MergeRequestBuilder, merge_request};
pub use test_step::{StepBuilder, step};
pub use test_work_item::{WorkItemBuilder, without_history, work_item};
