//! Builders of small factories, work items, label changes and merge requests for the unit tests.

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::check::Check;
use factory_domain::client::Client;
use factory_domain::factory::Factory;
use factory_domain::feature_source::FeatureSource;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::line::{Exit, Line, LineDestination, LineOnly, ParkedTank};
use factory_domain::merge_request::MergeRequest;
use factory_domain::step::{Step, StepRequirement};
use factory_domain::storage::Storage;
use factory_domain::synced_factory::SyncedFactory;
use factory_domain::work_item::WorkItem;

use crate::positioned_factory::PositionedFactory;
use crate::positioned_work_item::positioned_work_items;
use crate::snapshot_period::SnapshotPeriod;
use crate::work_item_with_history::{WorkItemWithHistory, work_items_with_history};

/// The start of that day of December 2026 (the 7th is a Monday, the 12th and 13th a weekend).
pub fn december(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 0, 0, 0).unwrap()
}

pub fn december_noon(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 12, 0, 0).unwrap()
}

pub fn step(label: &str, places: u32, expected_days: f64) -> Step {
    Step {
        name: label.to_string(),
        label: label.to_string(),
        places,
        expected_days,
        requires: vec![],
    }
}

pub fn review_step(label: &str, places: u32, expected_days: f64) -> Step {
    Step {
        requires: vec![StepRequirement::MergeRequest, StepRequirement::Reviewer],
        ..step(label, places, expected_days)
    }
}

pub fn line(key: &str, steps: Vec<Step>, destination: LineDestination) -> Line {
    Line {
        key: key.to_string(),
        name: key.to_string(),
        steps,
        exits: vec![],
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

pub fn with_exit(mut line: Line, label: &str) -> Line {
    line.exits.push(Exit {
        name: label.to_string(),
        label: label.to_string(),
    });
    line
}

/// A storage named after its label, with the priority prefix `priority::`.
pub fn with_storage(mut line: Line, label: &str, capacity: Option<u32>) -> Line {
    line.storage = Some(Storage {
        name: label.to_string(),
        label: label.to_string(),
        capacity,
        priority_prefix: "priority::".to_string(),
    });
    line
}

/// One more parked tank, named after its label.
pub fn with_parked(mut line: Line, label: &str) -> Line {
    line.parked.push(ParkedTank {
        name: label.to_string(),
        label: label.to_string(),
    });
    line
}

pub fn with_category(mut line: Line, label: &str) -> Line {
    line.category = Some(label.to_string());
    line
}

/// Restricts the line to the work items of a client (by its key), to those created by e-mail or not, or both.
pub fn with_only(mut line: Line, client: Option<&str>, by_email: Option<bool>) -> Line {
    line.only = Some(LineOnly {
        client: client.map(str::to_string),
        by_email,
        no_other_category: false,
    });
    line
}

/// Restricts the line to the work items carrying no category of another line.
pub fn with_no_other_category(mut line: Line) -> Line {
    line.only = Some(LineOnly {
        client: None,
        by_email: None,
        no_other_category: true,
    });
    line
}

/// Three lines where the category decides: `bugs` (category `kind::bug`, only for work items of no other category,
/// storage `bug::new`, step `bug::analyze`), `dev` (category `cat::dev`, storage `dev::backlog`, steps `dev::doing`
/// and `dev::go-prod`), `support` (category `cat::support`, steps `support::doing` and `dev::go-prod`).
pub fn category_first() -> Factory {
    factory(vec![
        with_no_other_category(with_category(
            with_storage(
                line("bugs", vec![step("bug::analyze", 1, 1.0)], feeds("dev")),
                "bug::new",
                None,
            ),
            "kind::bug",
        )),
        with_category(
            with_storage(
                line(
                    "dev",
                    vec![step("dev::doing", 1, 1.0), step("dev::go-prod", 1, 1.0)],
                    ends(),
                ),
                "dev::backlog",
                None,
            ),
            "cat::dev",
        ),
        with_category(
            line(
                "support",
                vec![step("support::doing", 1, 1.0), step("dev::go-prod", 1, 1.0)],
                ends(),
            ),
            "cat::support",
        ),
    ])
}

/// A client named after its key.
pub fn client(key: &str, label: Option<&str>, projects: &[&str]) -> Client {
    Client {
        key: key.to_string(),
        name: key.to_string(),
        label: label.map(str::to_string),
        projects: projects.iter().map(|path| path.to_string()).collect(),
    }
}

/// Three support belts sharing the category `cat::support`, the storage `support::new` and the step `support::doing`:
/// `haropa-email` (the client Haropa, created by e-mail), `haropa` (the client Haropa), `support` (everything else).
/// Haropa is told by the label `Haropa` or by the projects under `acme/clients/haropa`.
pub fn support_belts() -> Factory {
    let belt = |key: &str| {
        with_category(
            with_storage(
                line(key, vec![step("support::doing", 1, 1.0)], ends()),
                "support::new",
                None,
            ),
            "cat::support",
        )
    };
    let mut factory = factory(vec![
        with_only(belt("haropa-email"), Some("haropa"), Some(true)),
        with_only(belt("haropa"), Some("haropa"), None),
        belt("support"),
    ]);
    factory.clients = vec![client("haropa", Some("Haropa"), &["acme/clients/haropa"])];
    factory
}

/// The work item, created from an e-mail of a client.
pub fn by_email(mut work_item: WorkItem) -> WorkItem {
    work_item.created_by_email = true;
    work_item
}

pub fn feeds(key: &str) -> LineDestination {
    LineDestination::Feeds {
        line: key.to_string(),
    }
}

pub fn ends() -> LineDestination {
    LineDestination::EndsAt {
        state: "released".to_string(),
    }
}

pub fn factory(lines: Vec<Line>) -> Factory {
    Factory {
        gitlab: GitlabScope::default(),
        feature_source: FeatureSource::Epic,
        lines,
        checks: vec![],
        ore: false,
        clients: vec![],
    }
}

pub fn check(name: &str, applies_to: &str, pattern: &str) -> Check {
    Check {
        name: name.to_string(),
        applies_to: applies_to.to_string(),
        pattern: pattern.to_string(),
    }
}

/// An open work item created on Monday 7 December 2026 at midnight, with a due date far ahead.
pub fn work_item(id: i64, labels: &[&str]) -> WorkItem {
    WorkItem {
        id,
        iid: id,
        project_path: "group/project".to_string(),
        title: format!("Item {id}"),
        description: None,
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/group/project/-/issues/{id}"),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: chrono::NaiveDate::from_ymd_opt(2027, 6, 30),
        created_at: december(7),
        updated_at: december(7),
        closed_at: None,
        labels: labels.iter().map(|label| label.to_string()).collect(),
        created_by_email: false,
    }
}

/// The work item with no label change, merge request, feature or client.
pub fn without_history(work_item: &WorkItem) -> WorkItemWithHistory<'_> {
    WorkItemWithHistory {
        work_item,
        label_changes: vec![],
        merge_requests: vec![],
        feature_ids: vec![],
        client_key: None,
    }
}

/// These work items synced alone: no label change, merge request nor feature.
pub fn synced_work_items(work_items: &[WorkItem]) -> SyncedFactory {
    SyncedFactory {
        work_items: work_items.to_vec(),
        ..SyncedFactory::default()
    }
}

/// The floor as it stands at `now`, counting everything ever released.
pub fn everything_until(now: DateTime<Utc>) -> SnapshotPeriod {
    SnapshotPeriod {
        now,
        released_since: None,
    }
}

pub fn positioned_factory<'a>(
    factory: &'a Factory,
    synced_factory: &'a SyncedFactory,
    snapshot_period: &'a SnapshotPeriod,
) -> PositionedFactory<'a> {
    let work_items_with_history = work_items_with_history(factory, synced_factory);
    let positioned_work_items = positioned_work_items(
        factory,
        work_items_with_history,
        snapshot_period.released_since,
    );
    PositionedFactory::new(factory, positioned_work_items, snapshot_period)
}

pub fn added(work_item_id: i64, label: &str, changed_at: DateTime<Utc>) -> LabelChange {
    LabelChange {
        work_item_id,
        label: label.to_string(),
        action: LabelAction::Added,
        changed_at,
    }
}

pub fn merge_request(
    id: i64,
    work_item_id: i64,
    repository: &str,
    reviewers: &[&str],
) -> MergeRequest {
    MergeRequest {
        id,
        iid: id,
        repository: repository.to_string(),
        work_item_id: Some(work_item_id),
        title: format!("Merge request {id}"),
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/{repository}/-/merge_requests/{id}"),
        reviewers: reviewers.iter().map(|name| name.to_string()).collect(),
        created_at: december(7),
        updated_at: december(7),
        merged_at: None,
    }
}
