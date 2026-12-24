use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use factory_domain::feature_source::FeatureSource;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::iteration::Iteration;
use factory_domain::work_item::WorkItem;
use serde::Deserialize;

use crate::error::GitlabError;
use crate::feature_of_issue::{EpicJson, features_of_issue};
use crate::fetch_pages::encode_path;
use crate::gitlab_client::GitlabClient;
use crate::issue::Issue;

#[derive(Debug, Deserialize)]
struct IssueJson {
    id: i64,
    iid: i64,
    title: String,
    description: Option<String>,
    state: String,
    web_url: String,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    assignees: Vec<UserJson>,
    epic: Option<EpicJson>,
    iteration: Option<IterationJson>,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    closed_at: Option<DateTime<Utc>>,
    references: ReferencesJson,
    /// `issue`, `incident`, `task`…; `ticket` for an issue created from an e-mail sent to the support address.
    issue_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserJson {
    username: String,
}

#[derive(Debug, Deserialize)]
struct IterationJson {
    title: Option<String>,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
struct ReferencesJson {
    /// `group/project#12`
    full: String,
}

impl GitlabClient {
    /// Every issue (open and closed) of the configured groups (subgroups included) and projects
    /// updated at or after `since`, or all of them when `since` is `None`. An issue found through
    /// both a group and a project appears once.
    pub async fn changed_issues(
        &self,
        scope: &GitlabScope,
        feature_source: &FeatureSource,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Issue>, GitlabError> {
        if matches!(feature_source, FeatureSource::Parent) {
            return Err(GitlabError::ParentFeatureSourceNotSupported);
        }
        let mut query = vec![("scope", "all".to_string()), ("state", "all".to_string())];
        if let Some(since) = since {
            query.push((
                "updated_after",
                since.to_rfc3339_opts(SecondsFormat::Secs, true),
            ));
        }
        let mut issues: Vec<Issue> = Vec::new();
        let places = scope
            .groups
            .iter()
            .map(|group| {
                (
                    format!("/groups/{}/issues", encode_path(group)),
                    format!("group `{group}`"),
                )
            })
            .chain(scope.projects.iter().map(|project| {
                (
                    format!("/projects/{}/issues", encode_path(project)),
                    format!("project `{project}`"),
                )
            }));
        for (path, what) in places {
            for json in self.get_all::<IssueJson>(&path, &query, &what).await? {
                if issues.iter().any(|known| known.work_item.id == json.id) {
                    continue;
                }
                issues.push(to_issue(json, feature_source)?);
            }
        }
        Ok(issues)
    }
}

fn to_issue(json: IssueJson, feature_source: &FeatureSource) -> Result<Issue, GitlabError> {
    let features = features_of_issue(feature_source, json.epic.as_ref(), &json.labels)?;
    let project_path = json
        .references
        .full
        .rsplit_once('#')
        .map_or(json.references.full.as_str(), |(path, _)| path)
        .to_string();
    Ok(Issue {
        work_item: WorkItem {
            id: json.id,
            iid: json.iid,
            project_path,
            title: json.title,
            description: json.description,
            state: json.state,
            web_url: json.web_url,
            assignees: json
                .assignees
                .into_iter()
                .map(|user| user.username)
                .collect(),
            iteration: json.iteration.map(|iteration| Iteration {
                title: iteration.title.unwrap_or_default(),
                start_date: iteration.start_date,
                due_date: iteration.due_date,
            }),
            start_date: json.start_date,
            due_date: json.due_date,
            created_at: json.created_at,
            updated_at: json.updated_at,
            closed_at: json.closed_at,
            labels: json.labels,
            created_by_email: json.issue_type.as_deref() == Some("ticket"),
        },
        features,
    })
}
