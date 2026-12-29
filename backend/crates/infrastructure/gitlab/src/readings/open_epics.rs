use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use serde::Deserialize;

use crate::error::GitlabError;
use crate::requests::encoded_path::encoded_path;
use crate::requests::gitlab_client::GitlabClient;

/// An epic as the epic list of a group shows it.
#[derive(Debug, Deserialize)]
struct OpenEpicJson {
    id: i64,
    title: String,
    web_url: Option<String>,
}

impl GitlabClient {
    /// Every open epic of the configured groups, their subgroups included; an epic found through two groups appears once.
    /// The single projects of the scope have no epics of their own.
    pub async fn open_epics(
        &self,
        gitlab_scope: &GitlabScope,
    ) -> Result<Vec<Feature>, GitlabError> {
        let query: [(&str, String); 1] = [("state", "opened".to_string())];
        let mut open_features: Vec<Feature> = Vec::new();
        for group_path in &gitlab_scope.groups {
            let path: String = format!("/groups/{}/epics", encoded_path(group_path));
            let resource_read: String = format!("the epics of group `{group_path}`");
            for open_epic_json in self
                .get_all::<OpenEpicJson>(&path, &query, &resource_read)
                .await?
            {
                let feature_id: String = open_epic_json.id.to_string();
                if open_features
                    .iter()
                    .all(|open_feature: &Feature| open_feature.id != feature_id)
                {
                    open_features.push(Feature {
                        id: feature_id,
                        title: open_epic_json.title,
                        web_url: open_epic_json.web_url,
                        state: Some(FeatureState::Opened),
                    });
                }
            }
        }
        Ok(open_features)
    }
}
