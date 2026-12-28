//! The GitLab client against a local mock HTTP server serving the fixtures in `fixtures/`; no network is used.

#[path = "captured_log/captured_log.rs"]
mod captured_log;

use chrono::DateTime;
use reqwest::header::HeaderValue;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::MutexGuard;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use chrono::{TimeZone, Utc};
use factory_application::ports::gitlab::gitlab_reader::Issue;
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::label::Label;
use factory_gitlab::{GitlabClient, GitlabError};

use crate::captured_log::CapturedLog;

const TOKEN: &str = "test-token-not-real";
/// Not the token the mock accepts.
const REFUSED_TOKEN: &str = "wrong-token";
const ISSUES_PAGE_1_JSON: &str = include_str!("fixtures/issues_page_1.json");
const ISSUES_PAGE_2_JSON: &str = include_str!("fixtures/issues_page_2.json");
const LABEL_EVENTS_JSON: &str = include_str!("fixtures/resource_label_events.json");
const RELATED_MERGE_REQUESTS_JSON: &str = include_str!("fixtures/related_merge_requests.json");
const OPEN_EPICS_JSON: &str = include_str!("fixtures/open_epics.json");

/// The issue whose label events and related merge requests the mock serves: its id across GitLab, and its number in
/// its project, which the addresses of the two carry.
const ASKED_WORK_ITEM_ID: i64 = 76;
const ASKED_WORK_ITEM_IID: i64 = 6;
/// The two pages of the mock hold one issue each.
const SERVED_ISSUE_COUNT: usize = 2;
/// The mock serves two open epics to every group.
const SERVED_EPIC_COUNT: usize = 2;
/// How many times the client asks again after a 429 before it gives up.
const RETRY_LIMIT: u32 = 5;

/// Every request the mock received, as `path?query`.
type ReceivedRequests = Arc<Mutex<Vec<String>>>;

fn json(body: &'static str) -> Response {
    ([("content-type", "application/json")], body).into_response()
}

async fn issues(
    State(received_requests): State<ReceivedRequests>,
    Path(group_or_project_path): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    received_requests
        .lock()
        .unwrap()
        .push(format!("{group_or_project_path} {query:?}"));
    if headers
        .get("private-token")
        .and_then(|header_value: &HeaderValue| header_value.to_str().ok())
        != Some(TOKEN)
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match group_or_project_path.as_str() {
        "missing" => StatusCode::NOT_FOUND.into_response(),
        "secret" => StatusCode::FORBIDDEN.into_response(),
        "failing" => (
            StatusCode::INTERNAL_SERVER_ERROR,
            [("content-type", "application/json")],
            r#"{"message": "500 Internal Server Error", "issue_title": "A private title"}"#,
        )
            .into_response(),
        "behind-a-proxy" => (StatusCode::BAD_GATEWAY, "A private page").into_response(),
        "busy" => {
            // First request is refused with Retry-After: 0, the retry is served.
            let is_first_request: bool = received_requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request: &&String| request.starts_with("busy"))
                .count()
                == 1;
            if is_first_request {
                return (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "0")]).into_response();
            }
            json(ISSUES_PAGE_2_JSON)
        }
        "always-busy" => (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "0")]).into_response(),
        _ => match query.get("page").map(String::as_str) {
            Some("2") => json(ISSUES_PAGE_2_JSON),
            _ => (
                [("content-type", "application/json"), ("x-next-page", "2")],
                ISSUES_PAGE_1_JSON,
            )
                .into_response(),
        },
    }
}

async fn label_events(Path((_project, iid)): Path<(String, i64)>) -> Response {
    assert_eq!(iid, ASKED_WORK_ITEM_IID);
    json(LABEL_EVENTS_JSON)
}

async fn related_merge_requests(Path((_project, _iid)): Path<(String, i64)>) -> Response {
    json(RELATED_MERGE_REQUESTS_JSON)
}

async fn epics(
    State(received_requests): State<ReceivedRequests>,
    Path(group_or_project_path): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    received_requests
        .lock()
        .unwrap()
        .push(format!("epics of {group_or_project_path} {query:?}"));
    match group_or_project_path.as_str() {
        "secret" => StatusCode::FORBIDDEN.into_response(),
        _ => json(OPEN_EPICS_JSON),
    }
}

/// Starts the mock on a free local port and returns a client for it, with the requests it receives.
async fn client() -> (GitlabClient, ReceivedRequests) {
    client_with_token(TOKEN).await
}

async fn client_with_token(token: &str) -> (GitlabClient, ReceivedRequests) {
    let received_requests: ReceivedRequests = Arc::default();
    let app: Router = Router::new()
        .route("/api/v4/groups/{group_or_project_path}/issues", get(issues))
        .route(
            "/api/v4/projects/{group_or_project_path}/issues",
            get(issues),
        )
        .route("/api/v4/groups/{group_or_project_path}/epics", get(epics))
        .route(
            "/api/v4/projects/{project}/issues/{iid}/resource_label_events",
            get(label_events),
        )
        .route(
            "/api/v4/projects/{project}/issues/{iid}/related_merge_requests",
            get(related_merge_requests),
        )
        .with_state(received_requests.clone());
    let listener: TcpListener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (
        GitlabClient::new(&format!("http://{address}/"), token).unwrap(),
        received_requests,
    )
}

fn group_scope(path: &str) -> GitlabScope {
    GitlabScope {
        groups: vec![path.to_string()],
        projects: vec![],
    }
}

/// Every issue of the group, whenever it changed.
fn whole_group(path: &str) -> IssuesToRead {
    IssuesToRead {
        gitlab_scope_part: GitlabScopePart::Group {
            path: path.to_string(),
        },
        updated_since: None,
    }
}

/// The two issues of the mock, one per page: one open with everything set, one closed that a customer sent by e-mail.
async fn two_issues() -> [Issue; 2] {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let issues: Vec<Issue> = client
        .changed_issues(&[whole_group("example-group")], &FeatureSourcePlan::Epic)
        .await
        .unwrap();
    issues.try_into().expect("the mock serves two issues")
}

#[tokio::test]
async fn every_page_of_the_issues_changed_since_an_instant_is_asked_for() {
    let (client, received_requests): (GitlabClient, Arc<Mutex<Vec<String>>>) = client().await;
    let updated_since: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 1, 8, 30, 0).unwrap();
    let issues: Vec<Issue> = client
        .changed_issues(
            &[IssuesToRead {
                updated_since: Some(updated_since),
                ..whole_group("example-group")
            }],
            &FeatureSourcePlan::Epic,
        )
        .await
        .unwrap();
    assert_eq!(issues.len(), SERVED_ISSUE_COUNT);
    let requests_text: String = received_requests.lock().unwrap().join("\n");
    for expected_query in [
        "2026-12-01T08:30:00Z",
        "\"page\": \"2\"",
        "\"per_page\": \"100\"",
    ] {
        assert!(requests_text.contains(expected_query), "{requests_text}");
    }
}

#[tokio::test]
async fn an_issue_becomes_a_work_item_with_all_it_says() {
    let [Issue { work_item, .. }, _]: [Issue; 2] = two_issues().await;
    assert_eq!(work_item.id, ASKED_WORK_ITEM_ID);
    assert_eq!(work_item.project_path, "example-group/connectors");
    assert_eq!(work_item.assignees, ["user-a"]);
    assert_eq!(
        work_item.labels,
        [Label::from("dev::review"), Label::from("feature::Billing")]
    );
    assert_eq!(work_item.iteration.unwrap().title, "Sprint 12");
    assert_eq!(work_item.due_date.unwrap().to_string(), "2027-01-15");
}

#[tokio::test]
async fn an_issue_belongs_to_the_feature_of_its_epic() {
    let [issue_with_epic, _]: [Issue; 2] = two_issues().await;
    assert_eq!(issue_with_epic.features[0].source_ref, "41");
    assert_eq!(issue_with_epic.features[0].title, "Billing connector");
}

#[tokio::test]
async fn an_issue_without_an_epic_belongs_to_no_feature() {
    let [_, issue_without_epic]: [Issue; 2] = two_issues().await;
    assert!(issue_without_epic.features.is_empty());
}

#[tokio::test]
async fn an_issue_of_a_project_in_a_sub_group_keeps_the_whole_path_of_its_project() {
    let [_, sub_group_issue]: [Issue; 2] = two_issues().await;
    assert_eq!(
        sub_group_issue.work_item.project_path,
        "example-group/sub/web"
    );
}

#[tokio::test]
async fn a_closed_issue_keeps_that_it_is_closed_and_since_when() {
    let [_, closed_issue]: [Issue; 2] = two_issues().await;
    assert_eq!(closed_issue.work_item.state, "closed");
    assert!(closed_issue.work_item.closed_at.is_some());
}

/// The type `ticket` is what GitLab gives an issue created from an e-mail.
#[tokio::test]
async fn only_an_issue_of_the_type_ticket_was_created_by_email() {
    let [ordinary_issue, ticket_issue]: [Issue; 2] = two_issues().await;
    assert!(!ordinary_issue.work_item.created_by_email);
    assert!(ticket_issue.work_item.created_by_email);
}

#[tokio::test]
async fn without_a_since_instant_no_updated_after_is_sent() {
    let (client, received_requests): (GitlabClient, Arc<Mutex<Vec<String>>>) = client().await;
    client
        .changed_issues(&[whole_group("example-group")], &FeatureSourcePlan::Epic)
        .await
        .unwrap();
    assert!(
        !received_requests
            .lock()
            .unwrap()
            .join("\n")
            .contains("updated_after")
    );
}

#[tokio::test]
async fn each_group_is_asked_only_for_what_changed_since_its_own_instant() {
    let (client, received_requests): (GitlabClient, Arc<Mutex<Vec<String>>>) = client().await;
    let recent_issues_to_read: IssuesToRead = IssuesToRead {
        updated_since: Some(Utc.with_ymd_and_hms(2026, 12, 1, 8, 30, 0).unwrap()),
        ..whole_group("read-group")
    };
    client
        .changed_issues(
            &[recent_issues_to_read, whole_group("new-group")],
            &FeatureSourcePlan::Epic,
        )
        .await
        .unwrap();
    for request in received_requests.lock().unwrap().iter() {
        assert_eq!(
            request.contains("updated_after"),
            request.starts_with("read-group"),
            "{request}"
        );
    }
}

#[tokio::test]
async fn an_issue_found_through_a_group_then_a_project_is_read_once() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let project_issues_to_read: IssuesToRead = IssuesToRead {
        gitlab_scope_part: GitlabScopePart::Project {
            path: "example-group/connectors".to_string(),
        },
        updated_since: None,
    };
    let issues: Vec<Issue> = client
        .changed_issues(
            &[whole_group("example-group"), project_issues_to_read],
            &FeatureSourcePlan::Epic,
        )
        .await
        .unwrap();
    // The project returns the issues of the group again.
    assert_eq!(issues.len(), SERVED_ISSUE_COUNT);
}

#[tokio::test]
async fn a_label_with_the_configured_prefix_becomes_the_feature() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let feature_source: FeatureSourcePlan = FeatureSourcePlan::LabelPrefix {
        label_prefix: "feature::".to_string(),
    };
    let issues: Vec<Issue> = client
        .changed_issues(&[whole_group("example-group")], &feature_source)
        .await
        .unwrap();
    assert_eq!(issues[0].features[0].title, "Billing");
    assert_eq!(issues[0].features[0].source_ref, "feature::Billing");
}

fn two_groups_with_a_project() -> GitlabScope {
    GitlabScope {
        groups: vec![
            "example-group".to_string(),
            "example-group/sub-group".to_string(),
        ],
        projects: vec!["example-group/api".to_string()],
    }
}

#[tokio::test]
async fn an_epic_listed_under_two_groups_is_read_once() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let open_epics: Vec<FeatureAtSource> = client
        .open_epics(&two_groups_with_a_project())
        .await
        .unwrap();
    assert_eq!(open_epics.len(), SERVED_EPIC_COUNT);
}

#[tokio::test]
async fn an_open_epic_becomes_a_feature_with_its_title_page_and_state() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let open_epics: Vec<FeatureAtSource> = client
        .open_epics(&two_groups_with_a_project())
        .await
        .unwrap();
    assert_eq!(
        open_epics[0],
        FeatureAtSource {
            source_ref: "41".to_string(),
            title: "Billing connector".to_string(),
            web_url: Some("https://gitlab.example.com/groups/example-group/-/epics/3".to_string()),
            state: Some(FeatureState::Opened),
        }
    );
}

#[tokio::test]
async fn each_group_is_asked_once_for_its_epics_and_no_project_is() {
    let (client, received_requests): (GitlabClient, Arc<Mutex<Vec<String>>>) = client().await;
    client
        .open_epics(&two_groups_with_a_project())
        .await
        .unwrap();
    let received_requests: MutexGuard<'_, Vec<String>> = received_requests.lock().unwrap();
    let asked_for: Vec<&str> = received_requests
        .iter()
        .filter_map(|request: &String| request.split(" {").next())
        .collect();
    assert_eq!(
        asked_for,
        ["epics of example-group", "epics of example-group/sub-group"]
    );
}

#[tokio::test]
async fn only_the_open_epics_are_asked_for() {
    let (client, received_requests): (GitlabClient, Arc<Mutex<Vec<String>>>) = client().await;
    client
        .open_epics(&two_groups_with_a_project())
        .await
        .unwrap();
    let received_requests: MutexGuard<'_, Vec<String>> = received_requests.lock().unwrap();
    assert!(
        received_requests
            .iter()
            .all(|request: &String| request.contains("\"state\": \"opened\""))
    );
}

#[tokio::test]
async fn a_group_whose_epics_cannot_be_read_says_so() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let error: GitlabError = client.open_epics(&group_scope("secret")).await.unwrap_err();
    assert!(matches!(error, GitlabError::Forbidden { .. }));
    assert!(error.to_string().contains("the epics of group `secret`"));
}

#[tokio::test]
async fn the_parent_feature_source_is_refused_clearly() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let error: GitlabError = client
        .changed_issues(&[whole_group("example-group")], &FeatureSourcePlan::Parent)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        GitlabError::ParentFeatureSourceNotSupported
    ));
}

/// The error of a client with that token reading the issues of `group_path`.
async fn error_of_failed_read(token: &str, group_path: &str) -> GitlabError {
    let (client, _): (GitlabClient, ReceivedRequests) = client_with_token(token).await;
    client
        .changed_issues(&[whole_group(group_path)], &FeatureSourcePlan::Epic)
        .await
        .unwrap_err()
}

#[tokio::test]
async fn the_error_about_a_missing_group_names_it() {
    let gitlab_error: GitlabError = error_of_failed_read(TOKEN, "missing").await;
    assert!(matches!(gitlab_error, GitlabError::NotFound { .. }));
    assert!(gitlab_error.to_string().contains("group `missing`"));
}

#[tokio::test]
async fn the_error_about_a_forbidden_group_names_the_scope_the_token_needs() {
    let gitlab_error: GitlabError = error_of_failed_read(TOKEN, "secret").await;
    assert!(gitlab_error.to_string().contains("read_api"));
}

#[tokio::test]
async fn the_error_about_a_refused_token_names_its_setting() {
    let gitlab_error: GitlabError = error_of_failed_read(REFUSED_TOKEN, "example-group").await;
    assert!(gitlab_error.to_string().contains("GITLAB_TOKEN"));
}

#[tokio::test]
async fn a_429_is_retried_after_the_wait_it_names() {
    let (client, received_requests): (GitlabClient, Arc<Mutex<Vec<String>>>) = client().await;
    let issues: Vec<Issue> = client
        .changed_issues(&[whole_group("busy")], &FeatureSourcePlan::Epic)
        .await
        .unwrap();
    let issue_count_of_the_last_page: usize = 1;
    assert_eq!(issues.len(), issue_count_of_the_last_page);
    let refused_request_and_retry_count: usize = 2;
    assert_eq!(
        received_requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request: &&String| request.starts_with("busy"))
            .count(),
        refused_request_and_retry_count
    );
}

#[tokio::test]
async fn a_429_that_never_ends_becomes_an_error() {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let error: GitlabError = client
        .changed_issues(&[whole_group("always-busy")], &FeatureSourcePlan::Epic)
        .await
        .unwrap_err();
    assert!(matches!(error, GitlabError::RateLimited { .. }));
}

/// The work item whose label events and related merge requests are asked for. The client reads only its id, its number
/// and its project; the rest is there because a work item has it.
fn asked_work_item() -> WorkItem {
    let created_at: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    WorkItem {
        id: ASKED_WORK_ITEM_ID,
        iid: ASKED_WORK_ITEM_IID,
        project_path: "example-group/connectors".to_string(),
        title: "Billing connector".to_string(),
        description: None,
        state: "opened".to_string(),
        web_url: "https://gitlab.example.com/example-group/connectors/-/issues/6".to_string(),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: None,
        created_at,
        updated_at: created_at,
        closed_at: None,
        labels: vec![],
        created_by_email: false,
    }
}

/// The label changes the mock serves; one of its four events is about a label deleted since.
async fn label_changes() -> Vec<LabelChange> {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    client.label_changes(&asked_work_item()).await.unwrap()
}

#[tokio::test]
async fn a_label_event_becomes_a_change_of_the_label_it_names() {
    let label_changes: Vec<LabelChange> = label_changes().await;
    assert_eq!(label_changes[0].label, Label::from("dev::doing"));
}

#[tokio::test]
async fn a_label_event_that_adds_a_label_becomes_an_addition() {
    let label_changes: Vec<LabelChange> = label_changes().await;
    assert_eq!(label_changes[0].action, LabelAction::Added);
}

#[tokio::test]
async fn a_label_event_that_removes_a_label_becomes_a_removal() {
    let label_changes: Vec<LabelChange> = label_changes().await;
    assert_eq!(label_changes[1].action, LabelAction::Removed);
}

#[tokio::test]
async fn a_label_change_belongs_to_the_work_item_whose_events_were_asked_for() {
    let label_changes: Vec<LabelChange> = label_changes().await;
    assert_eq!(label_changes[0].work_item_id, ASKED_WORK_ITEM_ID);
}

#[tokio::test]
async fn an_event_about_a_label_deleted_since_is_skipped() {
    let label_changes: Vec<LabelChange> = label_changes().await;
    let changed_labels: Vec<Label> = label_changes
        .into_iter()
        .map(|label_change: LabelChange| label_change.label)
        .collect();
    // The event about the deleted label stands between the last two of these.
    assert_eq!(
        changed_labels,
        ["dev::doing", "dev::doing", "dev::review"].map(Label::from)
    );
}

async fn two_merge_requests() -> [MergeRequest; 2] {
    let (client, _): (GitlabClient, ReceivedRequests) = client().await;
    let merge_requests: Vec<MergeRequest> = client
        .related_merge_requests(&asked_work_item())
        .await
        .unwrap();
    merge_requests
        .try_into()
        .expect("the mock serves two merge requests")
}

#[tokio::test]
async fn a_related_merge_request_tells_its_repository() {
    let [open_merge_request, _]: [MergeRequest; 2] = two_merge_requests().await;
    assert_eq!(open_merge_request.repository, "example-group/api");
}

#[tokio::test]
async fn a_related_merge_request_tells_its_reviewers() {
    let [open_merge_request, _]: [MergeRequest; 2] = two_merge_requests().await;
    assert_eq!(open_merge_request.reviewers, ["user-b"]);
}

#[tokio::test]
async fn a_related_merge_request_belongs_to_the_work_item_it_was_asked_for() {
    let [open_merge_request, _]: [MergeRequest; 2] = two_merge_requests().await;
    assert_eq!(open_merge_request.work_item_id, Some(ASKED_WORK_ITEM_ID));
}

#[tokio::test]
async fn a_merged_merge_request_keeps_the_instant_it_was_merged() {
    let [_, merged_merge_request]: [MergeRequest; 2] = two_merge_requests().await;
    assert_eq!(merged_merge_request.state, "merged");
    assert!(merged_merge_request.merged_at.is_some());
}

#[tokio::test]
async fn a_merge_request_nobody_reviews_has_no_reviewer() {
    let [_, unreviewed_merge_request]: [MergeRequest; 2] = two_merge_requests().await;
    assert!(unreviewed_merge_request.reviewers.is_empty());
}

/// What the client writes to the log while failing to read the issues of `group_path`.
async fn log_of_failed_read(token: &str, group_path: &str) -> String {
    let captured_log: CapturedLog = CapturedLog::start();
    error_of_failed_read(token, group_path).await;
    captured_log.text()
}

#[tokio::test]
async fn the_log_of_a_failed_status_tells_what_was_read_with_the_message_of_gitlab() {
    let log: String = log_of_failed_read(TOKEN, "failing").await;
    assert!(log.contains("ERROR"), "{log}");
    assert!(
        log.contains("group `failing`: 500 Internal Server Error"),
        "{log}"
    );
}

#[tokio::test]
async fn the_rest_of_the_body_of_a_failed_answer_is_not_logged() {
    for group_path in ["failing", "behind-a-proxy"] {
        let log: String = log_of_failed_read(TOKEN, group_path).await;
        assert!(log.contains(group_path), "{log}");
        assert!(!log.contains("private"), "{log}");
    }
}

#[tokio::test]
async fn a_refused_token_is_not_logged() {
    let log: String = log_of_failed_read(REFUSED_TOKEN, "example-group").await;
    assert!(log.contains(StatusCode::UNAUTHORIZED.as_str()), "{log}");
    assert!(!log.contains(REFUSED_TOKEN), "{log}");
}

#[tokio::test]
async fn every_wait_on_a_429_is_logged() {
    let log: String = log_of_failed_read(TOKEN, "always-busy").await;
    // The mock names a wait of no time, so that the test does not wait.
    for retry_number in 1..=RETRY_LIMIT {
        let logged_wait: String = format!("retry {retry_number} of {RETRY_LIMIT} in 0 s");
        assert!(log.contains(&logged_wait), "{log}");
    }
}
