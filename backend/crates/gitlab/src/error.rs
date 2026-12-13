/// Everything that can go wrong reading from GitLab; each message says what to check.
#[derive(Debug, thiserror::Error)]
pub enum GitlabError {
    #[error(
        "GitLab refused the token while reading {what} (401): check GITLAB_TOKEN is valid and not expired"
    )]
    Unauthorized { what: String },
    #[error(
        "GitLab forbids reading {what} (403): check the token has the `read_api` scope and its user is a member of it"
    )]
    Forbidden { what: String },
    #[error(
        "GitLab does not know {what} (404): check the path in the `gitlab` section of factory.yaml (a full path, for example group/subgroup) and that the token's user can see it"
    )]
    NotFound { what: String },
    #[error("GitLab keeps answering 429 (too many requests) while reading {what}; try again later")]
    RateLimited { what: String },
    #[error("GitLab answered {status} while reading {what}")]
    Status { what: String, status: u16 },
    #[error("cannot reach GitLab while reading {what} (check GITLAB_URL): {source}")]
    Transport {
        what: String,
        source: reqwest::Error,
    },
    #[error("GitLab answered something unexpected while reading {what}: {message}")]
    Unexpected { what: String, message: String },
    #[error(
        "the feature source `parent` is not supported yet; use `epic` or `label_prefix` in factory.yaml"
    )]
    ParentFeatureSourceNotSupported,
}
