mod features_of_issue;

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use factory_application::ports::gitlab::gitlab_reader::Issue;
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::synced_work_item::iteration::Iteration;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::label::Label;
use serde::Deserialize;

use crate::answers_json::references_json::ReferencesJson;
use crate::answers_json::user_json::{UserJson, usernames};
use crate::error::GitlabError;
use crate::readings::changed_issues::features_of_issue::{
    EpicJson, ReadableFeatureSource, features_of_issue,
};
use crate::requests::encoded_path::encoded_path;
use crate::requests::gitlab_client::GitlabClient;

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

/// Where GitLab lists the issues of one group or project.
struct IssueList {
    /// Below `/api/v4`.
    url_path: String,
    /// Which list it is, for messages.
    resource_read: String,
}

impl GitlabClient {
    /// The issues, open and closed, of each group (subgroups included) or project. An issue found through
    /// both a group and a project appears once.
    pub async fn changed_issues(
        &self,
        issues_to_read: &[IssuesToRead],
        feature_source: &FeatureSourcePlan,
    ) -> Result<Vec<Issue>, GitlabError> {
        let readable_feature_source: ReadableFeatureSource<'_> =
            ReadableFeatureSource::of(feature_source)?;
        let mut issues: Vec<Issue> = Vec::new();
        for issues_of_part in issues_to_read {
            let issue_list: IssueList = issue_list_of(&issues_of_part.gitlab_scope_part);
            let query: Vec<(&str, String)> =
                query_for_issues_updated_since(issues_of_part.updated_since);
            let listed_issues_json: Vec<IssueJson> = self
                .get_all(&issue_list.url_path, &query, &issue_list.resource_read)
                .await?;
            for issue_json in listed_issues_json {
                if issues
                    .iter()
                    .all(|issue: &Issue| issue.work_item.id != issue_json.id)
                {
                    issues.push(to_issue(issue_json, &readable_feature_source));
                }
            }
        }
        Ok(issues)
    }
}

fn issue_list_of(gitlab_scope_part: &GitlabScopePart) -> IssueList {
    match gitlab_scope_part {
        GitlabScopePart::Group { path } => IssueList {
            url_path: format!("/groups/{}/issues", encoded_path(path)),
            resource_read: format!("group `{path}`"),
        },
        GitlabScopePart::Project { path } => IssueList {
            url_path: format!("/projects/{}/issues", encoded_path(path)),
            resource_read: format!("project `{path}`"),
        },
    }
}

fn query_for_issues_updated_since(
    updated_since: Option<DateTime<Utc>>,
) -> Vec<(&'static str, String)> {
    let mut query: Vec<(&str, String)> =
        vec![("scope", "all".to_string()), ("state", "all".to_string())];
    if let Some(updated_since) = updated_since {
        query.push((
            "updated_after",
            updated_since.to_rfc3339_opts(SecondsFormat::Secs, true),
        ));
    }
    query
}

fn to_issue(issue_json: IssueJson, readable_feature_source: &ReadableFeatureSource) -> Issue {
    let labels: Vec<Label> = issue_json.labels.into_iter().map(Label::from).collect();
    let features: Vec<Feature> =
        features_of_issue(readable_feature_source, issue_json.epic.as_ref(), &labels);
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
            iteration: issue_json
                .iteration
                .map(|iteration_json: IterationJson| Iteration {
                    title: iteration_json.title.unwrap_or_default(),
                    start_date: iteration_json.start_date,
                    due_date: iteration_json.due_date,
                }),
            start_date: issue_json.start_date,
            due_date: issue_json.due_date,
            created_at: issue_json.created_at,
            updated_at: issue_json.updated_at,
            closed_at: issue_json.closed_at,
            labels,
            created_by_email: issue_json.issue_type.as_deref() == Some("ticket"),
        },
        features,
    }
}
