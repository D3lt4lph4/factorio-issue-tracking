use chrono::{DateTime, Utc};
use factory_domain::label_change::{LabelAction, LabelChange};
use serde::Deserialize;

use crate::error::GitlabError;
use crate::fetch_pages::encode_path;
use crate::gitlab_client::GitlabClient;

#[derive(Debug, Deserialize)]
struct LabelEventJson {
    created_at: DateTime<Utc>,
    /// `null` when the label was deleted since.
    label: Option<LabelJson>,
    /// `add` or `remove`.
    action: String,
}

#[derive(Debug, Deserialize)]
struct LabelJson {
    name: String,
}

impl GitlabClient {
    /// The label events (added, removed) of one issue, as label changes of work item `work_item_id`.
    /// Events of labels deleted since are skipped: GitLab no longer says which label they were.
    pub async fn label_changes(
        &self,
        work_item_id: i64,
        project_path: &str,
        iid: i64,
    ) -> Result<Vec<LabelChange>, GitlabError> {
        let what = format!("the label events of issue {project_path}#{iid}");
        let path = format!(
            "/projects/{}/issues/{iid}/resource_label_events",
            encode_path(project_path)
        );
        let events: Vec<LabelEventJson> = self.get_all(&path, &[], &what).await?;
        let mut changes = Vec::new();
        for event in events {
            let Some(label) = event.label else { continue };
            let action = match event.action.as_str() {
                "add" => LabelAction::Added,
                "remove" => LabelAction::Removed,
                other => {
                    return Err(GitlabError::Unexpected {
                        what,
                        message: format!("unknown label event action `{other}`"),
                    });
                }
            };
            changes.push(LabelChange {
                work_item_id,
                label: label.name,
                action,
                changed_at: event.created_at,
            });
        }
        Ok(changes)
    }
}
