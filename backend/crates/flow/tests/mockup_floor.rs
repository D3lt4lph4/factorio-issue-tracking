//! Rebuilds the data of the factory floor mock-up (`mockup/project/Factory.dc.html`) and checks the snapshot shows what the mock-up shows.

use chrono::{DateTime, Datelike, Days, NaiveDate, TimeZone, Utc, Weekday};
use factory_domain::factory::Factory;
use factory_domain::feature::Feature;
use factory_domain::feature_membership::FeatureMembership;
use factory_domain::feature_source::FeatureSource;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::line::{Exit, Line, LineDestination};
use factory_domain::merge_request::MergeRequest;
use factory_domain::step::{Step, StepRequirement};
use factory_domain::synced_factory::SyncedFactory;
use factory_domain::work_item::WorkItem;
use factory_flow::{
    FloorSnapshot, SnapshotPeriod, StationFloor, StationState, StuckAt, floor_snapshot,
};

/// Monday 14 December 2026, midnight UTC.
fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 14, 0, 0, 0).unwrap()
}

/// The instant `days` whole working days before `now` (which is a midnight).
fn working_days_before(days: u32) -> DateTime<Utc> {
    let mut cursor = now();
    let mut left = days;
    while left > 0 {
        cursor = cursor - Days::new(1);
        if !matches!(cursor.weekday(), Weekday::Sat | Weekday::Sun) {
            left -= 1;
        }
    }
    cursor
}

/// Station of the mock-up: name, label, places, expected days, requires reviewers.
fn step(name: &str, label: &str, places: u32, expected_days: f64, review: bool) -> Step {
    Step {
        name: name.to_string(),
        label: label.to_string(),
        places,
        expected_days,
        requires: if review {
            vec![StepRequirement::MergeRequest, StepRequirement::Reviewer]
        } else {
            vec![]
        },
    }
}

fn line(
    key: &str,
    name: &str,
    steps: Vec<Step>,
    exits: Vec<Exit>,
    destination: LineDestination,
) -> Line {
    Line {
        key: key.to_string(),
        name: name.to_string(),
        steps,
        exits,
        storage: None,
        category: None,
        only: None,
        group: None,
        flows: factory_domain::line::ColumnFlow::Down,
        parked: vec![],
        ships_by: factory_domain::line::Shipping::Rocket,
        destination,
    }
}

fn feeds_development() -> LineDestination {
    LineDestination::Feeds {
        line: "development".to_string(),
    }
}

/// The four lines of the mock-up, with its places and expected days.
fn mockup_factory() -> Factory {
    Factory {
        gitlab: GitlabScope::default(),
        feature_source: FeatureSource::Epic,
        lines: vec![
            line(
                "functional",
                "Functional requirements",
                vec![
                    step("Drafting", "functional::draft", 2, 5.0, false),
                    step("Validation", "functional::validation", 2, 3.0, false),
                ],
                vec![Exit {
                    name: "Closed without development".to_string(),
                    label: "functional::no-dev".to_string(),
                }],
                feeds_development(),
            ),
            line(
                "technical",
                "Technical requirements",
                vec![
                    step("Drafting", "technical::draft", 2, 5.0, false),
                    step("Validation", "technical::validation", 1, 3.0, false),
                ],
                vec![],
                feeds_development(),
            ),
            line(
                "bugs",
                "Client bugs",
                vec![
                    step("Qualifying", "support::qualifying", 2, 2.0, false),
                    step("Reproducing", "support::reproducing", 2, 2.0, false),
                ],
                vec![],
                feeds_development(),
            ),
            line(
                "development",
                "Development",
                vec![
                    step("Doing", "dev::doing", 4, 4.0, false),
                    step("Review", "dev::review", 2, 2.0, true),
                    step("Test", "dev::test", 2, 3.0, false),
                    step("Release", "dev::to-release", 2, 2.0, false),
                ],
                vec![],
                LineDestination::EndsAt {
                    state: "released".to_string(),
                },
            ),
        ],
        checks: vec![],
        ore: false,
        clients: vec![],
    }
}

const BILLING: i64 = 1;
const PORTAL: i64 = 2;
const ERP: i64 = 3;

/// An issue of the mock-up: id, title, assignee, days in step, feature (0 = none), merge requests (repository, reviewer).
type MockIssue = (
    i64,
    &'static str,
    &'static str,
    u32,
    i64,
    &'static [(&'static str, Option<&'static str>)],
);

fn mockup_issues() -> Vec<(&'static str, MockIssue)> {
    vec![
        (
            "functional::draft",
            (305, "Scope of the billing connector", "CM", 2, BILLING, &[]),
        ),
        (
            "functional::draft",
            (
                298,
                "Single sign-on for the client portal",
                "CM",
                4,
                PORTAL,
                &[],
            ),
        ),
        (
            "functional::validation",
            (301, "Stock levels sync, both directions", "AK", 2, ERP, &[]),
        ),
        (
            "technical::draft",
            (294, "Order status push to the ERP", "JD", 6, ERP, &[]),
        ),
        (
            "technical::draft",
            (292, "Retry policy for failed syncs", "JD", 3, ERP, &[]),
        ),
        (
            "technical::validation",
            (290, "Product catalogue import", "SB", 7, BILLING, &[]),
        ),
        (
            "technical::validation",
            (288, "Audit log export", "AK", 5, PORTAL, &[]),
        ),
        (
            "technical::validation",
            (286, "Webhook payload format", "SB", 4, BILLING, &[]),
        ),
        (
            "support::reproducing",
            (409, "Sync stops at midnight", "LM", 1, 0, &[]),
        ),
        (
            "dev::doing",
            (
                214,
                "Token refresh for the CRM connector",
                "AK",
                3,
                BILLING,
                &[],
            ),
        ),
        (
            "dev::doing",
            (219, "Batch import of contacts", "SB", 11, BILLING, &[]),
        ),
        (
            "dev::doing",
            (222, "Pagination in the orders API", "LM", 1, ERP, &[]),
        ),
        (
            "dev::doing",
            (225, "Settings screen for connectors", "JD", 5, PORTAL, &[]),
        ),
        (
            "dev::doing",
            (231, "SFTP connector: retry on timeout", "LM", 2, ERP, &[]),
        ),
        (
            "dev::doing",
            (236, "Export mapping for invoices", "SB", 9, BILLING, &[]),
        ),
        (
            "dev::review",
            (
                207,
                "Webhook signature check",
                "JD",
                6,
                BILLING,
                &[("api", Some("AK")), ("connectors", None)],
            ),
        ),
        (
            "dev::review",
            (
                211,
                "Rate limit handling",
                "AK",
                1,
                ERP,
                &[("api", Some("JD"))],
            ),
        ),
        (
            "dev::review",
            (
                203,
                "Field mapping editor",
                "CM",
                5,
                PORTAL,
                &[("web", Some("LM"))],
            ),
        ),
        (
            "dev::review",
            (205, "Import log screen", "SB", 4, PORTAL, &[("web", None)]),
        ),
        (
            "dev::review",
            (
                209,
                "Timezone handling in exports",
                "LM",
                3,
                ERP,
                &[("api", Some("CM")), ("web", Some("CM"))],
            ),
        ),
        (
            "dev::review",
            (
                212,
                "Health check endpoint",
                "AK",
                2,
                ERP,
                &[("api", Some("SB"))],
            ),
        ),
        (
            "dev::review",
            (213, "Paging of sync history", "JD", 2, PORTAL, &[]),
        ),
        (
            "dev::test",
            (198, "CSV delimiter detection", "SB", 2, BILLING, &[]),
        ),
    ]
}

fn work_item(id: i64, title: &str, labels: &[&str]) -> WorkItem {
    WorkItem {
        id,
        iid: id,
        project_path: "acme/connectors".to_string(),
        title: title.to_string(),
        description: None,
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/acme/connectors/-/issues/{id}"),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: NaiveDate::from_ymd_opt(2027, 6, 30),
        created_at: Utc.with_ymd_and_hms(2026, 9, 1, 0, 0, 0).unwrap(),
        updated_at: now(),
        closed_at: None,
        labels: labels.iter().map(|label| label.to_string()).collect(),
        created_by_email: false,
    }
}

fn closed(id: i64, label: &str) -> WorkItem {
    let mut item = work_item(id, "Closed earlier", &[label]);
    item.state = "closed".to_string();
    item.closed_at = Some(working_days_before(3));
    item
}

fn mockup_synced_factory() -> SyncedFactory {
    let mut synced_factory = SyncedFactory {
        work_items: vec![],
        label_changes: vec![],
        merge_requests: vec![],
        features: [
            (BILLING, "Billing connector"),
            (PORTAL, "Client portal"),
            (ERP, "ERP sync"),
        ]
        .iter()
        .map(|(id, title)| Feature {
            id: *id,
            source_ref: id.to_string(),
            title: title.to_string(),
            web_url: None,
            state: None,
            synced_at: now(),
        })
        .collect(),
        feature_memberships: vec![],
    };
    let mut next_merge_request = 1000;
    for (label, (id, title, who, days, feature, merge_requests)) in mockup_issues() {
        let mut item = work_item(id, title, &[label]);
        item.assignees = vec![who.to_string()];
        synced_factory.work_items.push(item);
        synced_factory.label_changes.push(LabelChange {
            work_item_id: id,
            label: label.to_string(),
            action: LabelAction::Added,
            changed_at: working_days_before(days),
        });
        if feature != 0 {
            synced_factory.feature_memberships.push(FeatureMembership {
                work_item_id: id,
                feature_id: feature,
            });
        }
        for (repository, reviewer) in merge_requests {
            next_merge_request += 1;
            synced_factory.merge_requests.push(MergeRequest {
                id: next_merge_request,
                iid: next_merge_request,
                repository: repository.to_string(),
                work_item_id: Some(id),
                title: title.to_string(),
                state: "opened".to_string(),
                web_url: format!(
                    "https://gitlab.example/acme/{repository}/-/merge_requests/{next_merge_request}"
                ),
                reviewers: reviewer.iter().map(|name| name.to_string()).collect(),
                created_at: now(),
                updated_at: now(),
                merged_at: None,
            });
        }
    }
    // Already released: 3 of the billing connector, 1 of the client portal, 2 of the ERP sync.
    for (id, feature) in [
        (101, BILLING),
        (102, BILLING),
        (103, BILLING),
        (104, PORTAL),
        (105, ERP),
        (106, ERP),
    ] {
        synced_factory
            .work_items
            .push(closed(id, "dev::to-release"));
        synced_factory.feature_memberships.push(FeatureMembership {
            work_item_id: id,
            feature_id: feature,
        });
    }
    // Two closed without development.
    synced_factory
        .work_items
        .push(closed(150, "functional::no-dev"));
    synced_factory
        .work_items
        .push(closed(151, "functional::no-dev"));
    synced_factory
}

fn mockup_floor() -> FloorSnapshot {
    let snapshot_period = SnapshotPeriod {
        now: now(),
        released_since: None,
    };
    floor_snapshot(
        &mockup_factory(),
        &mockup_synced_factory(),
        &snapshot_period,
    )
}

fn station<'a>(floor: &'a FloorSnapshot, label: &str) -> &'a StationFloor {
    floor
        .line_floors
        .iter()
        .flat_map(|line| &line.station_floors)
        .find(|station| station.step_label == label)
        .unwrap()
}

#[test]
fn station_states_match_the_mockup() {
    let floor = mockup_floor();
    let state = |label: &str| station(&floor, label).station_state;
    assert_eq!(state("dev::review"), StationState::Bottleneck);
    assert_eq!(state("dev::doing"), StationState::Blocked);
    assert_eq!(state("dev::to-release"), StationState::Starved);
    assert_eq!(state("dev::test"), StationState::Running);
    assert_eq!(state("technical::validation"), StationState::Bottleneck);
    assert_eq!(state("technical::draft"), StationState::Blocked);
    assert_eq!(state("support::qualifying"), StationState::Starved);
    assert_eq!(state("support::reproducing"), StationState::Running);
    assert_eq!(state("functional::draft"), StationState::Running);
    assert_eq!(state("functional::validation"), StationState::Running);
}

#[test]
fn review_has_three_items_lacking_a_merge_request_or_reviewer() {
    let floor = mockup_floor();
    let review = station(&floor, "dev::review");
    assert_eq!(review.work_item_count_lacking_requirement, 3);
    assert_eq!(review.floor_items.len(), 7);
}

#[test]
fn billing_and_portal_are_stuck_in_review_but_erp_sync_is_not() {
    let floor = mockup_floor();
    let in_review = Some(StuckAt {
        line_key: "development".to_string(),
        step_label: "dev::review".to_string(),
    });
    let progress = |title: &str| {
        floor
            .feature_progresses
            .iter()
            .find(|f| f.title == title)
            .unwrap()
            .clone()
    };
    assert_eq!(progress("Billing connector").stuck_at, in_review);
    assert_eq!(progress("Client portal").stuck_at, in_review);
    assert_eq!(progress("ERP sync").stuck_at, None);
    assert_eq!(
        (
            progress("Billing connector").released_work_item_count,
            progress("Billing connector").open_work_item_count
        ),
        (3, 8)
    );
    assert_eq!(
        (
            progress("Client portal").released_work_item_count,
            progress("Client portal").open_work_item_count
        ),
        (1, 6)
    );
    assert_eq!(
        (
            progress("ERP sync").released_work_item_count,
            progress("ERP sync").open_work_item_count
        ),
        (2, 8)
    );
}

#[test]
fn released_and_exits_match_the_mockup() {
    let floor = mockup_floor();
    assert_eq!(floor.released_work_item_count, 6);
    assert_eq!(floor.line_floors[0].exit_counts[0].work_item_count, 2);
    assert_eq!(floor.off_floor_work_item_count, 0);
}
