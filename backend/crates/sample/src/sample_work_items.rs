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
    fn no_configured_line_places_nothing() {
        let factory = Factory {
            gitlab: Default::default(),
            feature_source: factory_domain::feature::FeatureSource::Epic,
            lines: vec![],
            checks: vec![],
        };
        // No configured line: nothing is placed.
        assert!(sample_work_items(&factory, Utc::now()).is_empty());
    }
}
