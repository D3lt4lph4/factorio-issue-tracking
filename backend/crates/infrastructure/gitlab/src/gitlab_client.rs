use reqwest::Client;
use std::time::Duration;

use crate::error::GitlabError;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const LONGEST_RETRY_WAIT: Duration = Duration::from_secs(120);

/// A connection to one GitLab instance with one token.
#[derive(Clone)]
pub struct GitlabClient {
    pub(crate) http_client: reqwest::Client,
    /// `<GITLAB_URL>/api/v4`, without a trailing slash.
    pub(crate) api_url: String,
    pub(crate) token: String,
    /// The longest the client waits when GitLab answers 429 with a `Retry-After`.
    pub(crate) longest_retry_wait: Duration,
}

impl GitlabClient {
    /// `base_url` is the address of the GitLab instance, for example `https://gitlab.example.com`.
    pub fn new(base_url: &str, token: &str) -> Result<Self, GitlabError> {
        let http_client: Client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|source: reqwest::Error| GitlabError::Transport {
                resource_read: "the HTTP client set-up".to_string(),
                source,
            })?;
        Ok(Self {
            http_client,
            api_url: format!("{}/api/v4", base_url.trim_end_matches('/')),
            token: token.to_string(),
            longest_retry_wait: LONGEST_RETRY_WAIT,
        })
    }
}
