//! The GitLab client against a local mock HTTP server serving the fixtures in `fixtures/`; no network is used.

#[path = "captured_log/captured_log.rs"]
mod captured_log;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use chrono::{TimeZone, Utc};
use factory_domain::feature_source::FeatureSource;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::label_change::LabelAction;
use factory_domain::work_item::WorkItem;
use factory_gitlab::{GitlabClient, GitlabError};

use crate::captured_log::CapturedLog;

const TOKEN: &str = "test-token-not-real";
const PAGE_1: &str = include_str!("fixtures/issues_page_1.json");
const PAGE_2: &str = include_str!("fixtures/issues_page_2.json");
const LABEL_EVENTS: &str = include_str!("fixtures/resource_label_events.json");
const RELATED_MERGE_REQUESTS: &str = include_str!("fixtures/related_merge_requests.json");
const OPEN_EPICS: &str = include_str!("fixtures/open_epics.json");

/// What the mock saw: every request as `path?query`.
type Seen = Arc<Mutex<Vec<String>>>;

fn json(body: &'static str) -> Response {
    ([("content-type", "application/json")], body).into_response()
}

async fn issues(
    State(seen): State<Seen>,
    Path(group_or_project_path): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    seen.lock()
        .unwrap()
        .push(format!("{group_or_project_path} {query:?}"));
    if headers.get("private-token").and_then(|v| v.to_str().ok()) != Some(TOKEN) {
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
            let first = seen
                .lock()
                .unwrap()
                .iter()
                .filter(|r| r.starts_with("busy"))
                .count()
                == 1;
            if first {
                return (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "0")]).into_response();
            }
            json(PAGE_2)
        }
        "always-busy" => (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "0")]).into_response(),
        _ => match query.get("page").map(String::as_str) {
            Some("2") => json(PAGE_2),
            _ => (
                [("content-type", "application/json"), ("x-next-page", "2")],
                PAGE_1,
            )
                .into_response(),
        },
    }
}

async fn label_events(Path((_project, iid)): Path<(String, i64)>) -> Response {
    assert_eq!(iid, 6);
    json(LABEL_EVENTS)
}

async fn related_merge_requests(Path((_project, _iid)): Path<(String, i64)>) -> Response {
    json(RELATED_MERGE_REQUESTS)
}

async fn epics(
    State(seen): State<Seen>,
    Path(group_or_project_path): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    seen.lock()
        .unwrap()
        .push(format!("epics of {group_or_project_path} {query:?}"));
    match group_or_project_path.as_str() {
        "secret" => StatusCode::FORBIDDEN.into_response(),
        _ => json(OPEN_EPICS),
    }
}

/// Starts the mock on a free local port and returns a client for it and the log of requests.
async fn client() -> (GitlabClient, Seen) {
    client_with_token(TOKEN).await
}

async fn client_with_token(token: &str) -> (GitlabClient, Seen) {
    let seen: Seen = Arc::default();
    let app = Router::new()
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
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (
        GitlabClient::new(&format!("http://{address}/"), token).unwrap(),
        seen,
    )
}

fn group(path: &str) -> GitlabScope {
    GitlabScope {
        groups: vec![path.to_string()],
        projects: vec![],
    }
}

#[tokio::test]
async fn issues_are_read_across_pages_and_mapped() {
    let (client, seen) = client().await;
    let since = Utc.with_ymd_and_hms(2026, 12, 1, 8, 30, 0).unwrap();
    let issues = client
        .changed_issues(&group("example-group"), &FeatureSource::Epic, Some(since))
        .await
        .unwrap();
    assert_eq!(issues.len(), 2);
    let first = &issues[0];
    assert_eq!(first.work_item.id, 76);
    assert_eq!(first.work_item.project_path, "example-group/connectors");
    assert_eq!(first.work_item.assignees, ["user-a"]);
    assert_eq!(first.work_item.labels, ["dev::review", "feature::Billing"]);
    assert_eq!(
        first.work_item.iteration.as_ref().unwrap().title,
        "Sprint 12"
    );
    assert_eq!(first.work_item.due_date.unwrap().to_string(), "2027-01-15");
    assert_eq!(first.features[0].source_ref, "41");
    assert_eq!(first.features[0].title, "Billing connector");
    let second = &issues[1];
    assert_eq!(second.work_item.project_path, "example-group/sub/web");
    assert_eq!(second.work_item.state, "closed");
    assert!(second.work_item.closed_at.is_some());
    assert!(second.features.is_empty());
    // The type `ticket` is what GitLab gives an issue created from an e-mail.
    assert!(!first.work_item.created_by_email);
    assert!(second.work_item.created_by_email);
    let log = seen.lock().unwrap().join("\n");
    assert!(log.contains("2026-12-01T08:30:00Z"), "{log}");
    assert!(log.contains("\"page\": \"2\""), "{log}");
    assert!(log.contains("\"per_page\": \"100\""), "{log}");
}

#[tokio::test]
async fn without_a_since_instant_no_updated_after_is_sent() {
    let (client, seen) = client().await;
    client
        .changed_issues(&group("example-group"), &FeatureSource::Epic, None)
        .await
        .unwrap();
    assert!(!seen.lock().unwrap().join("\n").contains("updated_after"));
}

#[tokio::test]
async fn label_prefix_gives_features_and_projects_are_read_too() {
    let (client, _) = client().await;
    let scope = GitlabScope {
        groups: vec!["example-group".to_string()],
        projects: vec!["example-group/connectors".to_string()],
    };
    let source = FeatureSource::LabelPrefix {
        prefix: "feature::".to_string(),
    };
    let issues = client.changed_issues(&scope, &source, None).await.unwrap();
    // The project returns the same two issues again: they are not duplicated.
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0].features[0].title, "Billing");
    assert_eq!(issues[0].features[0].source_ref, "feature::Billing");
}

#[tokio::test]
async fn the_open_epics_of_the_groups_are_read_once_each() {
    let (client, seen) = client().await;
    let scope = GitlabScope {
        groups: vec![
            "example-group".to_string(),
            "example-group/sub-group".to_string(),
        ],
        projects: vec!["example-group/api".to_string()],
    };
    let epics = client.open_epics(&scope).await.unwrap();
    // The same two epics are listed under both groups.
    assert_eq!(epics.len(), 2);
    assert_eq!(epics[0].source_ref, "41");
    assert_eq!(epics[0].title, "Billing connector");
    assert_eq!(
        epics[0].web_url.as_deref(),
        Some("https://gitlab.example.com/groups/example-group/-/epics/3")
    );
    assert_eq!(
        epics[0].state,
        Some(factory_domain::feature::FeatureState::Opened)
    );
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert!(
        seen.iter()
            .all(|request| request.contains("\"state\": \"opened\""))
    );
    assert!(seen[1].starts_with("epics of example-group/sub-group"));
}

#[tokio::test]
async fn a_group_whose_epics_cannot_be_read_says_so() {
    let (client, _) = client().await;
    let error = client.open_epics(&group("secret")).await.unwrap_err();
    assert!(matches!(error, GitlabError::Forbidden { .. }));
    assert!(error.to_string().contains("the epics of group `secret`"));
}

#[tokio::test]
async fn the_parent_feature_source_is_refused_clearly() {
    let (client, _) = client().await;
    let error = client
        .changed_issues(&group("example-group"), &FeatureSource::Parent, None)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        GitlabError::ParentFeatureSourceNotSupported
    ));
}

#[tokio::test]
async fn errors_say_what_to_check() {
    let (client, _) = client().await;
    let message = |error: GitlabError| error.to_string();
    let not_found = client
        .changed_issues(&group("missing"), &FeatureSource::Epic, None)
        .await
        .unwrap_err();
    assert!(matches!(not_found, GitlabError::NotFound { .. }));
    assert!(message(not_found).contains("group `missing`"));
    let forbidden = client
        .changed_issues(&group("secret"), &FeatureSource::Epic, None)
        .await
        .unwrap_err();
    assert!(message(forbidden).contains("read_api"));

    let (wrong_token, _) = client_with_token("wrong").await;
    let unauthorized = wrong_token
        .changed_issues(&group("example-group"), &FeatureSource::Epic, None)
        .await
        .unwrap_err();
    assert!(message(unauthorized).contains("GITLAB_TOKEN"));
}

#[tokio::test]
async fn a_429_is_retried_after_the_wait_it_names() {
    let (client, seen) = client().await;
    let issues = client
        .changed_issues(&group("busy"), &FeatureSource::Epic, None)
        .await
        .unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(
        seen.lock()
            .unwrap()
            .iter()
            .filter(|r| r.starts_with("busy"))
            .count(),
        2
    );
}

#[tokio::test]
async fn a_429_that_never_ends_becomes_an_error() {
    let (client, _) = client().await;
    let error = client
        .changed_issues(&group("always-busy"), &FeatureSource::Epic, None)
        .await
        .unwrap_err();
    assert!(matches!(error, GitlabError::RateLimited { .. }));
}

/// The issue whose label events and related merge requests the mock serves.
fn work_item() -> WorkItem {
    let created_at = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    WorkItem {
        id: 76,
        iid: 6,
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

#[tokio::test]
async fn label_events_become_label_changes_and_deleted_labels_are_skipped() {
    let (client, _) = client().await;
    let changes = client.label_changes(&work_item()).await.unwrap();
    assert_eq!(changes.len(), 3);
    assert_eq!(changes[0].label, "dev::doing");
    assert_eq!(changes[0].action, LabelAction::Added);
    assert_eq!(changes[0].work_item_id, 76);
    assert_eq!(changes[1].action, LabelAction::Removed);
    assert_eq!(changes[2].label, "dev::review");
}

#[tokio::test]
async fn related_merge_requests_carry_reviewers_and_repository() {
    let (client, _) = client().await;
    let merge_requests = client.related_merge_requests(&work_item()).await.unwrap();
    assert_eq!(merge_requests.len(), 2);
    assert_eq!(merge_requests[0].repository, "example-group/api");
    assert_eq!(merge_requests[0].reviewers, ["user-b"]);
    assert_eq!(merge_requests[0].work_item_id, Some(76));
    assert_eq!(merge_requests[1].state, "merged");
    assert!(merge_requests[1].merged_at.is_some());
    assert!(merge_requests[1].reviewers.is_empty());
}

/// What the client writes to the log while failing to read the issues of `group_path`.
async fn log_of_failed_read(token: &str, group_path: &str) -> String {
    let captured_log = CapturedLog::start();
    let (client, _) = client_with_token(token).await;
    client
        .changed_issues(&group(group_path), &FeatureSource::Epic, None)
        .await
        .unwrap_err();
    captured_log.text()
}

#[tokio::test]
async fn a_failed_status_is_logged_with_what_was_read_and_the_message_of_gitlab() {
    let log = log_of_failed_read(TOKEN, "failing").await;
    assert!(log.contains("ERROR"), "{log}");
    assert!(
        log.contains("group `failing`: 500 Internal Server Error"),
        "{log}"
    );
}

#[tokio::test]
async fn the_rest_of_the_body_of_a_failed_answer_is_not_logged() {
    for group_path in ["failing", "behind-a-proxy"] {
        let log = log_of_failed_read(TOKEN, group_path).await;
        assert!(log.contains(group_path), "{log}");
        assert!(!log.contains("private"), "{log}");
    }
}

#[tokio::test]
async fn a_refused_token_is_not_logged() {
    let log = log_of_failed_read("wrong-token", "example-group").await;
    assert!(log.contains("401"), "{log}");
    assert!(!log.contains("wrong-token"), "{log}");
}

#[tokio::test]
async fn every_wait_on_a_429_is_logged() {
    let log = log_of_failed_read(TOKEN, "always-busy").await;
    for retry in 1..=5 {
        assert!(log.contains(&format!("retry {retry} of 5 in 0 s")), "{log}");
    }
}
