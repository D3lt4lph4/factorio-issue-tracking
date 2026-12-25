mod features_of_issue;

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use factory_domain::feature::FeatureAtSource;
use factory_domain::feature_source::FeatureSource;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::iteration::Iteration;
use factory_domain::work_item::WorkItem;
use serde::Deserialize;

use crate::changed_issues::features_of_issue::{
    EpicJson, ReadableFeatureSource, features_of_issue,
};
use crate::encoded_path::encoded_path;
use crate::error::GitlabError;
use crate::gitlab_client::GitlabClient;
use crate::references_json::ReferencesJson;
use crate::user_json::{UserJson, usernames};

/// An issue read from GitLab, with the features it belongs to under the configured feature source.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub work_item: WorkItem,
    pub features: Vec<FeatureAtSource>,
}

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
struct IterationJson {
    title: Option<String>,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
}

/// The issues of one configured group or project, as GitLab lists them.
struct IssueList {
    /// Below `/api/v4`.
    url_path: String,
    /// Which list it is, for messages.
    resource_read: String,
}

impl GitlabClient {
    /// Every issue (open and closed) of the configured groups (subgroups included) and projects
    /// updated at or after `since`, or all of them when `since` is `None`. An issue found through
    /// both a group and a project appears once.
    pub async fn changed_issues(
        &self,
        gitlab_scope: &GitlabScope,
        feature_source: &FeatureSource,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Issue>, GitlabError> {
        let readable_feature_source = ReadableFeatureSource::of(feature_source)?;
        let mut query = vec![("scope", "all".to_string()), ("state", "all".to_string())];
        if let Some(since) = since {
            query.push((
                "updated_after",
                since.to_rfc3339_opts(SecondsFormat::Secs, true),
            ));
        }
        let mut issues: Vec<Issue> = Vec::new();
        for issue_list in issue_lists(gitlab_scope) {
            let listed_issues_json: Vec<IssueJson> = self
                .get_all(&issue_list.url_path, &query, &issue_list.resource_read)
                .await?;
            for issue_json in listed_issues_json {
                if issues
                    .iter()
                    .all(|issue| issue.work_item.id != issue_json.id)
                {
                    issues.push(to_issue(issue_json, &readable_feature_source));
                }
            }
        }
        Ok(issues)
    }
}

fn issue_lists(gitlab_scope: &GitlabScope) -> Vec<IssueList> {
    let group_lists = gitlab_scope.groups.iter().map(|group_path| IssueList {
        url_path: format!("/groups/{}/issues", encoded_path(group_path)),
        resource_read: format!("group `{group_path}`"),
    });
    let project_lists = gitlab_scope.projects.iter().map(|project_path| IssueList {
        url_path: format!("/projects/{}/issues", encoded_path(project_path)),
        resource_read: format!("project `{project_path}`"),
    });
    group_lists.chain(project_lists).collect()
}

fn to_issue(issue_json: IssueJson, readable_feature_source: &ReadableFeatureSource) -> Issue {
    let features = features_of_issue(
        readable_feature_source,
        issue_json.epic.as_ref(),
        &issue_json.labels,
    );
    Issue {
        work_item: WorkItem {
            id: issue_json.id,
            iid: issue_json.iid,
            project_path: issue_json.references.project_path().to_string(),
            title: issue_json.title,
            description: issue_json.description,
            state: issue_json.state,
            web_url: issue_json.web_url,
            assignees: usernames(issue_json.assignees),
            iteration: issue_json.iteration.map(|iteration_json| Iteration {
                title: iteration_json.title.unwrap_or_default(),
                start_date: iteration_json.start_date,
                due_date: iteration_json.due_date,
            }),
            start_date: issue_json.start_date,
            due_date: issue_json.due_date,
            created_at: issue_json.created_at,
            updated_at: issue_json.updated_at,
            closed_at: issue_json.closed_at,
            labels: issue_json.labels,
            created_by_email: issue_json.issue_type.as_deref() == Some("ticket"),
        },
        features,
    }
}
