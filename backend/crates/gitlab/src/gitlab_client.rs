use std::time::Duration;

use crate::error::GitlabError;

/// A connection to one GitLab instance with one token.
pub struct GitlabClient {
    pub(crate) http: reqwest::Client,
    /// `<GITLAB_URL>/api/v4`, without a trailing slash.
    pub(crate) api_url: String,
    pub(crate) token: String,
    /// The longest the client waits when GitLab answers 429 with a `Retry-After`.
    pub(crate) longest_wait: Duration,
}

impl GitlabClient {
    /// `base_url` is the address of the GitLab instance, for example `https://gitlab.example.com`.
    pub fn new(base_url: &str, token: &str) -> Result<Self, GitlabError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|source| GitlabError::Transport {
                what: "the HTTP client set-up".to_string(),
                source,
            })?;
        Ok(Self {
            http,
            api_url: format!("{}/api/v4", base_url.trim_end_matches('/')),
            token: token.to_string(),
            longest_wait: Duration::from_secs(120),
        })
    }
}
