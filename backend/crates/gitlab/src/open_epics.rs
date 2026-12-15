use factory_domain::feature::{FeatureAtSource, FeatureState};
use factory_domain::gitlab_scope::GitlabScope;
use serde::Deserialize;

use crate::error::GitlabError;
use crate::fetch_pages::encode_path;
use crate::gitlab_client::GitlabClient;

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
        scope: &GitlabScope,
    ) -> Result<Vec<FeatureAtSource>, GitlabError> {
        let query = [("state", "opened".to_string())];
        let mut epics: Vec<FeatureAtSource> = Vec::new();
        for group in &scope.groups {
            let path = format!("/groups/{}/epics", encode_path(group));
            let what = format!("the epics of group `{group}`");
            for json in self.get_all::<OpenEpicJson>(&path, &query, &what).await? {
                let source_ref = json.id.to_string();
                if epics.iter().all(|known| known.source_ref != source_ref) {
                    epics.push(FeatureAtSource {
                        source_ref,
                        title: json.title,
                        web_url: json.web_url,
                        state: Some(FeatureState::Opened),
                    });
                }
            }
        }
        Ok(epics)
    }
}
