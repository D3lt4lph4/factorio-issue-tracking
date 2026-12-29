use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use sqlx::PgPool;

use crate::error::StoreError;

/// When the last sync that read this group or project to its end started; `None` when none ever did.
pub async fn last_read_at(
    database: &PgPool,
    gitlab_scope_part: &GitlabScopePart,
) -> Result<Option<DateTime<Utc>>, StoreError> {
    let (kind, path): (&str, &str) = kind_and_path(gitlab_scope_part);
    sqlx::query_scalar("SELECT last_read_at FROM gitlab_scope_part WHERE kind = $1 AND path = $2")
        .bind(kind)
        .bind(path)
        .fetch_optional(database)
        .await
        .map_err(StoreError::while_doing(format!(
            "reading when the GitLab {kind} `{path}` was last read"
        )))
}

/// Records that a sync started at `last_read_at` read this group or project to its end.
pub async fn save_last_read_at(
    database: &PgPool,
    gitlab_scope_part: &GitlabScopePart,
    last_read_at: DateTime<Utc>,
) -> Result<(), StoreError> {
    let (kind, path): (&str, &str) = kind_and_path(gitlab_scope_part);
    sqlx::query(
        "INSERT INTO gitlab_scope_part (kind, path, last_read_at) VALUES ($1, $2, $3)
         ON CONFLICT (kind, path) DO UPDATE SET last_read_at = EXCLUDED.last_read_at",
    )
    .bind(kind)
    .bind(path)
    .bind(last_read_at)
    .execute(database)
    .await
    .map_err(StoreError::while_doing(format!(
        "recording when the GitLab {kind} `{path}` was last read"
    )))?;
    Ok(())
}

fn kind_and_path(gitlab_scope_part: &GitlabScopePart) -> (&'static str, &str) {
    match gitlab_scope_part {
        GitlabScopePart::Group { path } => ("group", path),
        GitlabScopePart::Project { path } => ("project", path),
    }
}
