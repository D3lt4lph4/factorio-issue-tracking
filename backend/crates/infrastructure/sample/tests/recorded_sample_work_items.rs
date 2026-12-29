//! The sample work items of the repository's `factory.yaml` at a fixed instant, compared with a recorded file.

#[path = "../../../interface/tests/recorded/recorded_text.rs"]
mod recorded_text;

use chrono::DateTime;
use factory_domain::computed::floor_plan::FloorPlan;
use std::path::Path;

use chrono::{TimeZone, Utc};
use factory_application::ports::sample_work_items::{MadeUpFloor, SampleWorkItems};
use factory_sample::SampleScenario;

use crate::recorded_text::assert_matches_recorded_file;

#[test]
fn the_sample_work_items_of_the_repository_floor_configuration_are_the_recorded_ones() {
    let crate_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let floor_plan: FloorPlan = factory_host::factory_yaml_file::load_floor_plan(
        &crate_folder.join("../../../../factory.yaml"),
    )
    .unwrap();
    // Wednesday 16 December 2026: the entry times go back over several weekends.
    let now: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 16, 15, 0, 0).unwrap();

    let MadeUpFloor {
        synced_work_items,
        features,
    }: MadeUpFloor = SampleScenario.made_up_for(&floor_plan, now);

    assert_matches_recorded_file(
        &crate_folder.join("tests/recorded/sample_work_items.txt"),
        &format!("{synced_work_items:#?}\n{features:#?}\n"),
    );
}
