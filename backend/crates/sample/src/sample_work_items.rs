use chrono::{DateTime, Datelike, Days, NaiveDate, Utc, Weekday};
use factory_domain::factory::Factory;
use factory_domain::feature::FeatureAtSource;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::merge_request::MergeRequest;
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_domain::work_item::WorkItem;

const PROJECT: &str = "sample-group/connectors";
const BASE_ID: i64 = 9_000_000_000;

const BILLING: usize = 1;
const PORTAL: usize = 2;
const ERP: usize = 3;
const NO_FEATURE: usize = 0;

/// Where an item sits: the key of its line and the index of its step.
type Place = (&'static str, usize);

/// A merge request of an item: repository and reviewer.
type SampleMergeRequest = (&'static str, Option<&'static str>);

/// number, title, assignee, working days in the step, feature, merge requests.
type SampleItem = (
    i64,
    &'static str,
    &'static str,
    u32,
    usize,
    &'static [SampleMergeRequest],
);

/// The scenario of the factory floor mock-up: an overloaded review, a blocked doing, starved release.
const ON_THE_FLOOR: &[(Place, SampleItem)] = &[
    (
        ("functional", 0),
        (
            305,
            "Scope of the billing connector",
            "user-a",
            2,
            BILLING,
            &[],
        ),
    ),
    (
        ("functional", 0),
        (
            298,
            "Single sign-on for the client portal",
            "user-a",
            4,
            PORTAL,
            &[],
        ),
    ),
    (
        ("functional", 1),
        (
            301,
            "Stock levels sync, both directions",
            "user-b",
            2,
            ERP,
            &[],
        ),
    ),
    (
        ("technical", 0),
        (294, "Order status push to the ERP", "user-c", 6, ERP, &[]),
    ),
    (
        ("technical", 0),
        (292, "Retry policy for failed syncs", "user-c", 3, ERP, &[]),
    ),
    (
        ("technical", 1),
        (290, "Product catalogue import", "user-d", 7, BILLING, &[]),
    ),
    (
        ("technical", 1),
        (288, "Audit log export", "user-b", 5, PORTAL, &[]),
    ),
    (
        ("technical", 1),
        (286, "Webhook payload format", "user-d", 4, BILLING, &[]),
    ),
    (
        ("bugs", 1),
        (409, "Sync stops at midnight", "user-e", 1, NO_FEATURE, &[]),
    ),
    (
        ("development", 0),
        (
            214,
            "Token refresh for the CRM connector",
            "user-b",
            3,
            BILLING,
            &[],
        ),
    ),
    (
        ("development", 0),
        (219, "Batch import of contacts", "user-d", 11, BILLING, &[]),
    ),
    (
        ("development", 0),
        (222, "Pagination in the orders API", "user-e", 1, ERP, &[]),
    ),
    (
        ("development", 0),
        (
            225,
            "Settings screen for connectors",
            "user-c",
            5,
            PORTAL,
            &[],
        ),
    ),
    (
        ("development", 0),
        (
            231,
            "SFTP connector: retry on timeout",
            "user-e",
            2,
            ERP,
            &[],
        ),
    ),
    (
        ("development", 0),
        (
            236,
            "Export mapping for invoices",
            "user-d",
            9,
            BILLING,
            &[],
        ),
    ),
    (
        ("development", 1),
        (
            207,
            "Webhook signature check",
            "user-c",
            6,
            BILLING,
            &[("api", Some("user-b")), ("connectors", None)],
        ),
    ),
    (
        ("development", 1),
        (
            211,
            "Rate limit handling",
            "user-b",
            1,
            ERP,
            &[("api", Some("user-c"))],
        ),
    ),
    (
        ("development", 1),
        (
            203,
            "Field mapping editor",
            "user-a",
            5,
            PORTAL,
            &[("web", Some("user-e"))],
        ),
    ),
    (
        ("development", 1),
        (
            205,
            "Import log screen",
            "user-d",
            4,
            PORTAL,
            &[("web", None)],
        ),
    ),
    (
        ("development", 1),
        (
            209,
            "Timezone handling in exports",
            "user-e",
            3,
            ERP,
            &[("api", Some("user-a")), ("web", Some("user-a"))],
        ),
    ),
    (
        ("development", 1),
        (
            212,
            "Health check endpoint",
            "user-b",
            2,
            ERP,
            &[("api", Some("user-d"))],
        ),
    ),
    (
        ("development", 1),
        (213, "Paging of sync history", "user-c", 2, PORTAL, &[]),
    ),
    (
        ("development", 2),
        (198, "CSV delimiter detection", "user-d", 2, BILLING, &[]),
    ),
];

/// number, title, assignee (empty: none), working days stored, feature, priority.
type StoredSample = (i64, &'static str, &'static str, u32, usize, Option<u32>);

/// Not started, in the storage of the development line: varied priorities (some none), features and time stored.
const STORED: &[StoredSample] = &[
    (
        501,
        "Invoice PDF layout per client",
        "",
        40,
        BILLING,
        Some(1),
    ),
    (
        502,
        "Credit notes in the billing export",
        "user-a",
        12,
        BILLING,
        Some(1),
    ),
    (
        503,
        "Bulk retry from the sync history",
        "",
        22,
        ERP,
        Some(1),
    ),
    (
        504,
        "Dark mode for the client portal",
        "",
        55,
        PORTAL,
        Some(3),
    ),
    (505, "Warehouse codes mapping", "user-c", 8, ERP, Some(2)),
    (
        506,
        "Two-factor login for portal users",
        "",
        30,
        PORTAL,
        Some(1),
    ),
    (507, "Currency rounding rules", "", 18, BILLING, Some(2)),
    (
        508,
        "Connector health dashboard",
        "",
        70,
        NO_FEATURE,
        Some(3),
    ),
    (509, "Partial shipments in order sync", "", 26, ERP, Some(2)),
    (510, "Client logo on invoices", "", 64, BILLING, None),
    (
        511,
        "Portal password reset by email",
        "user-b",
        9,
        PORTAL,
        Some(1),
    ),
    (512, "Purchase orders import", "", 44, ERP, Some(3)),
    (513, "Tax codes per country", "", 37, BILLING, Some(2)),
    (514, "Search in the import log", "", 15, PORTAL, None),
    (515, "Sync pause and resume", "", 50, ERP, Some(2)),
    (516, "Usage report per connector", "", 80, NO_FEATURE, None),
    (517, "Discount lines in invoices", "", 21, BILLING, Some(3)),
    (518, "Portal language switch", "", 33, PORTAL, Some(3)),
    (519, "Serial numbers in stock sync", "", 47, ERP, None),
    (520, "Webhook replay tool", "user-d", 6, NO_FEATURE, Some(2)),
    (521, "Payment reminders", "", 29, BILLING, Some(1)),
    (522, "Portal session timeout setting", "", 58, PORTAL, None),
    (523, "Supplier list import", "", 41, ERP, Some(3)),
    (524, "Archive of sent invoices", "", 66, BILLING, None),
    (525, "Field mapping templates", "", 13, PORTAL, Some(2)),
    (526, "Order cancellation sync", "", 24, ERP, Some(1)),
    (
        527,
        "API keys rotation reminder",
        "",
        75,
        NO_FEATURE,
        Some(3),
    ),
    (528, "Pro forma invoices", "", 35, BILLING, Some(2)),
    (529, "Portal user roles", "", 19, PORTAL, Some(2)),
    (530, "Delivery address validation", "", 52, ERP, None),
    (531, "Billing contacts per site", "", 27, BILLING, None),
    (
        532,
        "Accessibility review of the portal",
        "",
        61,
        PORTAL,
        Some(3),
    ),
    (533, "Stock reservations", "", 16, ERP, Some(2)),
    (534, "Sandbox mode for connectors", "", 90, NO_FEATURE, None),
    (535, "Recurring invoices", "", 11, BILLING, Some(1)),
    (536, "Notification preferences", "", 43, PORTAL, None),
    (537, "Returns in order sync", "", 31, ERP, Some(3)),
    (538, "Late fee calculation", "", 57, BILLING, None),
    (539, "Portal audit trail", "", 38, PORTAL, Some(2)),
    (
        540,
        "Batch size setting for imports",
        "",
        20,
        NO_FEATURE,
        Some(3),
    ),
];

/// Closed three working days ago at the last step of the development line: (number, feature).
const RELEASED: &[(i64, usize)] = &[
    (101, BILLING),
    (102, BILLING),
    (103, BILLING),
    (104, PORTAL),
    (105, ERP),
    (106, ERP),
];

/// Closed three working days ago through the first exit of the functional line.
const CLOSED_THROUGH_EXIT: &[i64] = &[150, 151];

const FEATURES: [(&str, &str); 3] = [
    ("sample-billing", "Billing connector"),
    ("sample-portal", "Client portal"),
    ("sample-erp", "ERP sync"),
];

/// The made-up floor, placed on the steps of `factory` (items whose line or step is not configured are left out).
/// Every item entered its step the given number of working days before `now`.
pub fn sample_work_items(factory: &Factory, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
    let mut items = Vec::new();
    let mut next_merge_request = 0;
    for ((line, step), (number, title, assignee, days, feature, merge_requests)) in ON_THE_FLOOR {
        let Some(label) = step_label(factory, line, *step) else {
            continue;
        };
        let entered_at = working_days_before(now, *days);
        let mut item = work_item(*number, title, label, now, now);
        item.assignees = vec![assignee.to_string()];
        let mut synced = synced(item, *feature, Some((label, entered_at)));
        for (repository, reviewer) in *merge_requests {
            next_merge_request += 1;
            synced.merge_requests.push(merge_request(
                synced.work_item.id,
                next_merge_request,
                repository,
                *reviewer,
                now,
            ));
        }
        items.push(synced);
    }
    let storage = factory
        .lines
        .iter()
        .find(|line| line.key == "development")
        .and_then(|line| line.storage.as_ref());
    if let Some(storage) = storage {
        for (number, title, assignee, days, feature, priority) in STORED {
            let entered_at = working_days_before(now, *days);
            let mut item = work_item(*number, title, &storage.label, now, entered_at);
            if let Some(priority) = priority {
                item.labels
                    .push(format!("{}{priority}", storage.priority_prefix));
            }
            if !assignee.is_empty() {
                item.assignees = vec![assignee.to_string()];
            }
            items.push(synced(item, *feature, Some((&storage.label, entered_at))));
        }
    }
    let closed_at = working_days_before(now, 3);
    let released_label = factory
        .lines
        .iter()
        .find(|line| line.key == "development")
        .and_then(|line| line.steps.last())
        .map(|step| step.label.as_str());
    if let Some(label) = released_label {
        for (number, feature) in RELEASED {
            items.push(closed(*number, label, *feature, now, closed_at));
        }
    }
    let exit_label = factory
        .lines
        .iter()
        .find(|line| line.key == "functional")
        .and_then(|line| line.exits.first())
        .map(|exit| exit.label.as_str());
    if let Some(label) = exit_label {
        for number in CLOSED_THROUGH_EXIT {
            items.push(closed(*number, label, NO_FEATURE, now, closed_at));
        }
    }
    items
}

fn step_label<'a>(factory: &'a Factory, line: &str, step: usize) -> Option<&'a str> {
    let line = factory
        .lines
        .iter()
        .find(|candidate| candidate.key == line)?;
    Some(line.steps.get(step)?.label.as_str())
}

fn work_item(
    number: i64,
    title: &str,
    label: &str,
    now: DateTime<Utc>,
    updated_at: DateTime<Utc>,
) -> WorkItem {
    let id = BASE_ID + number;
    WorkItem {
        id,
        iid: number,
        project_path: PROJECT.to_string(),
        title: format!("TASK-{number} {title}"),
        description: None,
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/{PROJECT}/-/issues/{number}"),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: NaiveDate::from_ymd_opt(2027, 6, 30),
        created_at: working_days_before(now, 60),
        updated_at,
        closed_at: None,
        labels: vec![label.to_string()],
        created_by_email: false,
    }
}

fn closed(
    number: i64,
    label: &str,
    feature: usize,
    now: DateTime<Utc>,
    closed_at: DateTime<Utc>,
) -> SyncedWorkItem {
    let mut item = work_item(number, "Closed earlier", label, now, closed_at);
    item.state = "closed".to_string();
    item.closed_at = Some(closed_at);
    synced(item, feature, Some((label, closed_at)))
}

fn synced(
    work_item: WorkItem,
    feature: usize,
    entered: Option<(&str, DateTime<Utc>)>,
) -> SyncedWorkItem {
    SyncedWorkItem {
        label_changes: entered
            .map(|(label, changed_at)| LabelChange {
                work_item_id: work_item.id,
                label: label.to_string(),
                action: LabelAction::Added,
                changed_at,
            })
            .into_iter()
            .collect(),
        features: if feature == NO_FEATURE {
            vec![]
        } else {
            let (source_ref, title) = FEATURES[feature - 1];
            vec![FeatureAtSource {
                source_ref: source_ref.to_string(),
                title: title.to_string(),
                web_url: None,
                state: None,
            }]
        },
        merge_requests: vec![],
        work_item,
    }
}

fn merge_request(
    work_item_id: i64,
    number: i64,
    repository: &str,
    reviewer: Option<&str>,
    now: DateTime<Utc>,
) -> MergeRequest {
    MergeRequest {
        id: BASE_ID + 1000 + number,
        iid: number,
        repository: format!("sample-group/{repository}"),
        work_item_id: Some(work_item_id),
        title: "Sample merge request".to_string(),
        state: "opened".to_string(),
        web_url: format!(
            "https://gitlab.example/sample-group/{repository}/-/merge_requests/{number}"
        ),
        reviewers: reviewer.iter().map(|name| name.to_string()).collect(),
        created_at: now,
        updated_at: now,
        merged_at: None,
    }
}

/// The instant `days` working days (Monday to Friday) before `now`.
fn working_days_before(now: DateTime<Utc>, days: u32) -> DateTime<Utc> {
    let mut cursor = now;
    let mut left = days;
    while left > 0 {
        cursor = cursor - Days::new(1);
        if !matches!(cursor.weekday(), Weekday::Sat | Weekday::Sun) {
            left -= 1;
        }
    }
    cursor
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn weekends_do_not_count() {
        // Monday 14 December 2026: one working day before is Friday 11.
        let monday = Utc.with_ymd_and_hms(2026, 12, 14, 9, 0, 0).unwrap();
        assert_eq!(
            working_days_before(monday, 1),
            Utc.with_ymd_and_hms(2026, 12, 11, 9, 0, 0).unwrap()
        );
        assert_eq!(working_days_before(monday, 0), monday);
    }

    #[test]
    fn the_development_storage_gets_forty_items_with_and_without_a_priority() {
        let mut factory = Factory {
            gitlab: Default::default(),
            feature_source: factory_domain::feature_source::FeatureSource::Epic,
            lines: vec![factory_domain::line::Line {
                key: "development".to_string(),
                name: "Development".to_string(),
                steps: vec![],
                exits: vec![],
                storage: Some(factory_domain::storage::Storage {
                    name: "Backlog".to_string(),
                    label: "dev::backlog".to_string(),
                    capacity: Some(150),
                    priority_prefix: "priority::".to_string(),
                }),
                category: None,
                only: None,
                group: None,
                flows: factory_domain::line::ColumnFlow::Down,
                parked: vec![],
                ships_by: factory_domain::line::Shipping::Rocket,
                destination: factory_domain::line::LineDestination::EndsAt {
                    state: "released".to_string(),
                },
            }],
            checks: vec![],
            ore: false,
            clients: vec![],
        };
        let now = Utc.with_ymd_and_hms(2026, 12, 14, 9, 0, 0).unwrap();
        let stored = sample_work_items(&factory, now);
        assert_eq!(stored.len(), 40);
        assert!(
            stored
                .iter()
                .all(|item| item.work_item.labels[0] == "dev::backlog")
        );
        assert!(stored.iter().any(|item| item.work_item.labels.len() == 1));
        assert!(
            stored
                .iter()
                .any(|item| item.work_item.labels.contains(&"priority::1".to_string()))
        );
        factory.lines[0].storage = None;
        assert!(sample_work_items(&factory, now).is_empty());
    }

    #[test]
    fn no_configured_line_places_nothing() {
        let factory = Factory {
            gitlab: Default::default(),
            feature_source: factory_domain::feature_source::FeatureSource::Epic,
            lines: vec![],
            checks: vec![],
            ore: false,
            clients: vec![],
        };
        // No configured line: nothing is placed.
        assert!(sample_work_items(&factory, Utc::now()).is_empty());
    }
}
