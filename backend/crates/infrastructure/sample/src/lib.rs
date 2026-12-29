//! Made-up work items for running the issue factory without GitLab, placed on the steps of the configured lines, with entry times relative to a given instant.
//! It must contain no real names, no I/O and no clock, and may depend on `factory-domain` and `factory-application` only.

mod sample_features;
mod sample_scenario;
mod sample_work_items;
mod working_days_before;

pub use sample_scenario::SampleScenario;
pub use sample_work_items::sample_work_items;
