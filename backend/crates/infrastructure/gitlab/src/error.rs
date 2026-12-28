use factory_application::ports::gitlab::gitlab_read_error::GitlabReadError;

/// Everything that can go wrong reading from GitLab; each message says what to check.
#[derive(Debug, thiserror::Error)]
pub enum GitlabError {
    #[error(
        "GitLab refused the token while reading {resource_read} (401): check GITLAB_TOKEN is valid and not expired"
    )]
    Unauthorized { resource_read: String },
    #[error(
        "GitLab forbids reading {resource_read} (403): check the token has the `read_api` scope and its user is a member of it"
    )]
    Forbidden { resource_read: String },
    #[error(
        "GitLab does not know {resource_read} (404): check the path in the `gitlab` section of factory.yaml (a full path, for example group/subgroup) and that the token's user can see it"
    )]
    NotFound { resource_read: String },
    #[error(
        "GitLab keeps answering 429 (too many requests) while reading {resource_read}; try again later"
    )]
    RateLimited { resource_read: String },
    #[error("GitLab answered {status} while reading {resource_read}")]
    Status { resource_read: String, status: u16 },
    #[error("cannot reach GitLab while reading {resource_read} (check GITLAB_URL): {source}")]
    Transport {
        resource_read: String,
        source: reqwest::Error,
    },
    #[error("GitLab answered something unexpected while reading {resource_read}: {message}")]
    Unexpected {
        resource_read: String,
        message: String,
    },
    #[error(
        "the feature source `parent` is not supported yet; use `epic` or `label_prefix` in factory.yaml"
    )]
    ParentFeatureSourceNotSupported,
}

impl From<GitlabError> for GitlabReadError {
    fn from(gitlab_error: GitlabError) -> Self {
        Self::new(gitlab_error)
    }
}
