use reqwest::header::HeaderValue;
use std::time::Duration;

use reqwest::header::RETRY_AFTER;
use reqwest::{Response, StatusCode};
use serde::Deserialize;

use crate::error::GitlabError;
use crate::requests::error_with_causes::error_with_causes;
use crate::requests::gitlab_client::GitlabClient;

const MAX_RETRY_COUNT: u32 = 5;
const WAIT_WITHOUT_RETRY_AFTER: Duration = Duration::from_secs(10);
/// How much of GitLab's explanation of a refusal goes to the log.
const MAX_LOGGED_EXPLANATION_CHARS: usize = 300;

/// What GitLab says in the body of a refused request; which of the fields it fills depends on the refusal.
#[derive(Debug, Default, Deserialize)]
struct RefusalJson {
    message: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

impl GitlabClient {
    /// GETs `path` (below `/api/v4`). Waits and retries on 429 as `Retry-After` says;
    /// turns any other failed status into an error saying what to check. `resource_read` names the thing read, for messages.
    pub(crate) async fn send(
        &self,
        path: &str,
        query: &[(&str, String)],
        resource_read: &str,
    ) -> Result<Response, GitlabError> {
        let mut retry_count: u32 = 0;
        loop {
            let response: Response = self.send_once(path, query, resource_read).await?;
            let status: StatusCode = response.status();
            if status.is_success() {
                return Ok(response);
            }
            if status != StatusCode::TOO_MANY_REQUESTS || retry_count == MAX_RETRY_COUNT {
                log_refusal(response, resource_read).await;
                return Err(error_of_status(status, resource_read));
            }
            retry_count += 1;
            let retry_wait: Duration = self.wait_before_retry(&response, resource_read);
            tracing::warn!(
                "GitLab answered 429 (too many requests) while reading {resource_read}: retry {retry_count} of {MAX_RETRY_COUNT} in {} s",
                retry_wait.as_secs()
            );
            tokio::time::sleep(retry_wait).await;
        }
    }

    async fn send_once(
        &self,
        path: &str,
        query: &[(&str, String)],
        resource_read: &str,
    ) -> Result<Response, GitlabError> {
        self.http_client
            .get(format!("{}{path}", self.api_url))
            .header("PRIVATE-TOKEN", &self.token)
            .query(query)
            .send()
            .await
            .map_err(|source: reqwest::Error| {
                tracing::error!(
                    "cannot reach GitLab while reading {resource_read}: {}",
                    error_with_causes(&source)
                );
                GitlabError::Transport {
                    resource_read: resource_read.to_string(),
                    source,
                }
            })
    }

    /// The wait `Retry-After` asks for, up to the longest the client accepts.
    fn wait_before_retry(&self, response: &Response, resource_read: &str) -> Duration {
        let retry_after: Option<&HeaderValue> = response.headers().get(RETRY_AFTER);
        let seconds_asked: Option<u64> = retry_after
            .and_then(|header_value: &HeaderValue| header_value.to_str().ok())
            .and_then(|header_text: &str| header_text.trim().parse::<u64>().ok());
        let Some(seconds): Option<u64> = seconds_asked else {
            tracing::warn!(
                "GitLab's 429 while reading {resource_read} names no readable wait (Retry-After: {retry_after:?})"
            );
            return WAIT_WITHOUT_RETRY_AFTER.min(self.longest_retry_wait);
        };
        Duration::from_secs(seconds).min(self.longest_retry_wait)
    }
}

/// Writes the refusal to the log with GitLab's own explanation. A body of another shape (a proxy's page, for example)
/// is not written: it could hold private text.
async fn log_refusal(response: Response, resource_read: &str) {
    let status: StatusCode = response.status();
    let refusal_json: RefusalJson = response.json().await.unwrap_or_default();
    let explanation: String = [
        refusal_json.message,
        refusal_json.error,
        refusal_json.error_description,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
    .chars()
    .take(MAX_LOGGED_EXPLANATION_CHARS)
    .collect();
    if explanation.is_empty() {
        tracing::error!(
            "GitLab answered {status} while reading {resource_read}, without an explanation"
        );
    } else {
        tracing::error!("GitLab answered {status} while reading {resource_read}: {explanation}");
    }
}

fn error_of_status(status: StatusCode, resource_read: &str) -> GitlabError {
    let resource_read: String = resource_read.to_string();
    match status {
        StatusCode::TOO_MANY_REQUESTS => GitlabError::RateLimited { resource_read },
        StatusCode::UNAUTHORIZED => GitlabError::Unauthorized { resource_read },
        StatusCode::FORBIDDEN => GitlabError::Forbidden { resource_read },
        StatusCode::NOT_FOUND => GitlabError::NotFound { resource_read },
        _ => GitlabError::Status {
            resource_read,
            status: status.as_u16(),
        },
    }
}
