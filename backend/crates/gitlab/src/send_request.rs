use std::time::Duration;

use reqwest::{Response, StatusCode};

use crate::error::GitlabError;
use crate::gitlab_client::GitlabClient;

const MOST_RETRIES: u32 = 5;
const WAIT_WITHOUT_RETRY_AFTER: Duration = Duration::from_secs(10);

impl GitlabClient {
    /// GETs `path` (below `/api/v4`). Waits and retries on 429 as `Retry-After` says;
    /// turns 401, 403 and 404 into errors saying what to check. `what` names the thing read, for messages.
    pub(crate) async fn send(
        &self,
        path: &str,
        query: &[(&str, String)],
        what: &str,
    ) -> Result<Response, GitlabError> {
        let url = format!("{}{path}", self.api_url);
        let mut retries = 0;
        loop {
            let response = self
                .http
                .get(&url)
                .header("PRIVATE-TOKEN", &self.token)
                .query(query)
                .send()
                .await
                .map_err(|source| GitlabError::Transport {
                    what: what.to_string(),
                    source,
                })?;
            let status = response.status();
            let what = what.to_string();
            return match status {
                StatusCode::TOO_MANY_REQUESTS => {
                    if retries == MOST_RETRIES {
                        return Err(GitlabError::RateLimited { what });
                    }
                    retries += 1;
                    let wait = response
                        .headers()
                        .get("retry-after")
                        .and_then(|value| value.to_str().ok())
                        .and_then(|value| value.trim().parse::<u64>().ok())
                        .map_or(WAIT_WITHOUT_RETRY_AFTER, Duration::from_secs);
                    tokio::time::sleep(wait.min(self.longest_wait)).await;
                    continue;
                }
                StatusCode::UNAUTHORIZED => Err(GitlabError::Unauthorized { what }),
                StatusCode::FORBIDDEN => Err(GitlabError::Forbidden { what }),
                StatusCode::NOT_FOUND => Err(GitlabError::NotFound { what }),
                status if status.is_success() => Ok(response),
                status => Err(GitlabError::Status {
                    what,
                    status: status.as_u16(),
                }),
            };
        }
    }
}
