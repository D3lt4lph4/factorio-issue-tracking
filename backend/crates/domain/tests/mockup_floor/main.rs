//! Rebuilds the data of the floor mock-up (`mockup/project/Factory.dc.html`) and checks the snapshot shows what the mock-up shows.

mod mockup_features;
mod mockup_floor_configuration;
mod mockup_instants;
mod mockup_issues;
mod mockup_synced_floor;

use factory_domain::computed::progress_of_features::{FeatureProgress, StuckAt};
use factory_domain::computed::served_floor::exit_count::ExitCount;
use factory_domain::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use factory_domain::computed::served_floor::line_floor::LineFloor;
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::served_floor::station_floor::StationFloor;
use factory_domain::computed::stations::station_state::StationState;
use factory_domain::label::Label;

use crate::mockup_features::{BILLING_FEATURE_ID, ERP_FEATURE_ID, PORTAL_FEATURE_ID};
use crate::mockup_floor_configuration::mockup_floor_configuration;
use crate::mockup_instants::now;
use crate::mockup_synced_floor::mockup_synced_floor;

fn mockup_floor_snapshot() -> FloorSnapshot {
    let snapshot_period: SnapshotPeriod = SnapshotPeriod {
        now: now(),
        released_since: None,
    };
    floor_snapshot(
        &mockup_floor_configuration(),
        &mockup_synced_floor(),
        &snapshot_period,
    )
}

fn station_floor(step_label: &str) -> StationFloor {
    mockup_floor_snapshot()
        .line_floors
        .into_iter()
        .flat_map(|line_floor: LineFloor| line_floor.station_floors)
        .find(|station_floor: &StationFloor| station_floor.step_label.as_str() == step_label)
        .unwrap()
}

fn feature_progress(feature_id: i64) -> FeatureProgress {
    mockup_floor_snapshot()
        .feature_progresses
        .into_iter()
        .find(|feature_progress: &FeatureProgress| feature_progress.feature_id == feature_id)
        .unwrap()
}

#[test]
fn every_station_is_in_the_state_the_mockup_shows() {
    for (step_label, station_state) in [
        ("dev::review", StationState::Bottleneck),
        ("dev::doing", StationState::Blocked),
        ("dev::to-release", StationState::Starved),
        ("dev::test", StationState::Running),
        ("technical::validation", StationState::Bottleneck),
        ("technical::draft", StationState::Blocked),
        ("support::qualifying", StationState::Starved),
        ("support::reproducing", StationState::Running),
        ("functional::draft", StationState::Running),
        ("functional::validation", StationState::Running),
    ] {
        assert_eq!(
            station_floor(step_label).station_state,
            station_state,
            "station {step_label}"
        );
    }
}

#[test]
fn review_has_seven_work_items() {
    assert_eq!(station_floor("dev::review").floor_work_items.len(), 7);
}

#[test]
fn review_has_three_work_items_lacking_a_merge_request_or_reviewer() {
    assert_eq!(
        station_floor("dev::review").work_item_count_lacking_requirement,
        3
    );
}

#[test]
fn billing_and_portal_are_stuck_in_review_but_erp_sync_is_not() {
    let stuck_at_review: Option<StuckAt> = Some(StuckAt {
        line_key: "development".to_string(),
        step_label: Label::from("dev::review"),
    });
    assert_eq!(
        feature_progress(BILLING_FEATURE_ID).stuck_at,
        stuck_at_review
    );
    assert_eq!(
        feature_progress(PORTAL_FEATURE_ID).stuck_at,
        stuck_at_review
    );
    assert_eq!(feature_progress(ERP_FEATURE_ID).stuck_at, None);
}

#[test]
fn each_feature_has_the_released_and_open_counts_the_mockup_shows() {
    let released_and_open_counts: fn(i64) -> (u32, u32) = |feature_id: i64| {
        let feature_progress: FeatureProgress = feature_progress(feature_id);
        (
            feature_progress.released_work_item_count,
            feature_progress.open_work_item_count,
        )
    };
    assert_eq!(released_and_open_counts(BILLING_FEATURE_ID), (3, 8));
    assert_eq!(released_and_open_counts(PORTAL_FEATURE_ID), (1, 6));
    assert_eq!(released_and_open_counts(ERP_FEATURE_ID), (2, 8));
}

#[test]
fn six_work_items_are_released() {
    assert_eq!(mockup_floor_snapshot().released_work_item_count, 6);
}

#[test]
fn two_functional_requirements_were_closed_without_development() {
    let floor_snapshot: FloorSnapshot = mockup_floor_snapshot();
    let functional_line_floor: &LineFloor = floor_snapshot
        .line_floors
        .iter()
        .find(|line_floor: &&LineFloor| line_floor.key == "functional")
        .unwrap();
    assert_eq!(
        functional_line_floor.exit_counts,
        vec![ExitCount {
            label: Label::from("functional::no-dev"),
            work_item_count: 2
        }]
    );
}

#[test]
fn no_open_work_item_is_off_the_floor() {
    assert_eq!(mockup_floor_snapshot().off_floor_work_item_count, 0);
}
