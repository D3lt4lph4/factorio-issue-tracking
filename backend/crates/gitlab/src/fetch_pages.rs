use serde::de::DeserializeOwned;

use crate::error::GitlabError;
use crate::gitlab_client::GitlabClient;

impl GitlabClient {
    /// GETs every page of a list endpoint (100 per page, following `x-next-page` until it is empty).
    pub(crate) async fn get_all<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
        what: &str,
    ) -> Result<Vec<T>, GitlabError> {
        let mut all = Vec::new();
        let mut page = "1".to_string();
        loop {
            let mut page_query = query.to_vec();
            page_query.push(("per_page", "100".to_string()));
            page_query.push(("page", page));
            let response = self.send(path, &page_query, what).await?;
            let next = response
                .headers()
                .get("x-next-page")
                .and_then(|value| value.to_str().ok())
                .map(str::trim)
                .unwrap_or("")
                .to_string();
            let items: Vec<T> = response
                .json()
                .await
                .map_err(|error| GitlabError::Unexpected {
                    what: what.to_string(),
                    message: error.to_string(),
                })?;
            all.extend(items);
            if next.is_empty() {
                return Ok(all);
            }
            page = next;
        }
    }
}

/// A project or group path as one URL segment: slashes become `%2F`.
pub(crate) fn encode_path(path: &str) -> String {
    path.replace('/', "%2F")
}
