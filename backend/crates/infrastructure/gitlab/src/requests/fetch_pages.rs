use reqwest::Response;
use reqwest::header::HeaderValue;
use serde::de::DeserializeOwned;

use crate::error::GitlabError;
use crate::requests::error_with_causes::error_with_causes;
use crate::requests::gitlab_client::GitlabClient;

/// The most GitLab gives in one page.
const ITEMS_PER_PAGE: u32 = 100;

impl GitlabClient {
    /// GETs every page of a list endpoint (following `x-next-page` until it is empty).
    pub(crate) async fn get_all<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
        resource_read: &str,
    ) -> Result<Vec<T>, GitlabError> {
        let mut items_of_all_pages: Vec<T> = Vec::new();
        let mut page_number: String = "1".to_string();
        loop {
            let mut page_query: Vec<(&str, String)> = query.to_vec();
            page_query.push(("per_page", ITEMS_PER_PAGE.to_string()));
            page_query.push(("page", page_number));
            let response: Response = self.send(path, &page_query, resource_read).await?;
            let next_page_number: String = response
                .headers()
                .get("x-next-page")
                .and_then(|header_value: &HeaderValue| header_value.to_str().ok())
                .map(str::trim)
                .unwrap_or("")
                .to_string();
            let items_of_page: Vec<T> =
                response.json().await.map_err(|error: reqwest::Error| {
                    tracing::error!(
                        "GitLab answered something unexpected while reading {resource_read}: {}",
                        error_with_causes(&error)
                    );
                    GitlabError::Unexpected {
                        resource_read: resource_read.to_string(),
                        message: error.to_string(),
                    }
                })?;
            items_of_all_pages.extend(items_of_page);
            if next_page_number.is_empty() {
                return Ok(items_of_all_pages);
            }
            page_number = next_page_number;
        }
    }
}
