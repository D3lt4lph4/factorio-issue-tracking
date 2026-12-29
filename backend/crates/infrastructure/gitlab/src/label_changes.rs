use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::label::Label;
use serde::Deserialize;

use crate::encoded_path::encoded_path;
use crate::error::GitlabError;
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
    /// The label events (added, removed) of the issue `work_item` comes from, as its label changes.
    /// Events of labels deleted since are skipped: GitLab no longer says which label they were.
    pub async fn label_changes(
        &self,
        work_item: &WorkItem,
    ) -> Result<Vec<LabelChange>, GitlabError> {
        let resource_read: String = format!(
            "the label events of issue {}#{}",
            work_item.project_path, work_item.iid
        );
        let path: String = format!(
            "/projects/{}/issues/{}/resource_label_events",
            encoded_path(&work_item.project_path),
            work_item.iid
        );
        let label_events_json: Vec<LabelEventJson> =
            self.get_all(&path, &[], &resource_read).await?;
        let mut label_changes: Vec<LabelChange> = Vec::new();
        for label_event_json in label_events_json {
            let Some(label_json): Option<LabelJson> = label_event_json.label else {
                continue;
            };
            let action: LabelAction = match label_event_json.action.as_str() {
                "add" => LabelAction::Added,
                "remove" => LabelAction::Removed,
                unknown_action => {
                    return Err(GitlabError::Unexpected {
                        resource_read,
                        message: format!("unknown label event action `{unknown_action}`"),
                    });
                }
            };
            label_changes.push(LabelChange {
                work_item_id: work_item.id,
                label: Label::from(label_json.name),
                action,
                changed_at: label_event_json.created_at,
            });
        }
        Ok(label_changes)
    }
}
