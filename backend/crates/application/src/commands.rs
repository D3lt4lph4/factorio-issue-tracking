//! Every way the state changes, one file per action of the model (`model/tla/actions/Actions.tla`).

pub mod end_sync_run;
pub mod fail_interrupted_sync_runs;
pub mod fill_with_sample_work_items;
pub mod import_first_configuration;
pub mod note_reading_of_gitlab;
pub mod save_configuration;
pub mod save_open_features;
pub mod save_synced_work_item;
pub mod start_sync_run;
