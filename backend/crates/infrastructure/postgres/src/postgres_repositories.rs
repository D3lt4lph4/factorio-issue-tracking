use std::sync::Arc;

use chrono::{DateTime, Utc};
use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use factory_application::ports::repositories::feature_repository::FeatureRepository;
use factory_application::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use factory_application::ports::repositories::last_reading_of_gitlab_repository::LastReadingOfGitlabRepository;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::ports::repositories::sync_run_repository::{
    SyncRunRepository, SyncRunStart,
};
use factory_application::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::last_reading_of_gitlab::LastReadingOfGitlab;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_floor_configuration_document::json_document::document_of;
use futures::future::{BoxFuture, FutureExt, TryFutureExt};
use sqlx::PgPool;

use crate::repositories::copy_of_gitlab::copy_of_gitlab_transaction::PostgresCopyOfGitlabTransaction;
use crate::repositories::copy_of_gitlab::feature;
use crate::repositories::copy_of_gitlab::gitlab_scope_part;
use crate::repositories::copy_of_gitlab::synced_work_item;
use crate::repositories::floor_configuration;
use crate::repositories::sync_runs::sync_run;

/// The repositories of the application, kept in one Postgres database. Each method is on its own: what shares a transaction
/// goes through the one that `begin_transaction` gives.
pub struct PostgresRepositories {
    database: PgPool,
}

impl PostgresRepositories {
    pub fn new(database: PgPool) -> Self {
        Self { database }
    }

    /// Those of what is copied from GitLab, together.
    pub fn of_copy_of_gitlab(database: PgPool) -> CopyOfGitlabRepositories {
        let postgres_repositories: Arc<Self> = Arc::new(Self::new(database));
        CopyOfGitlabRepositories {
            synced_work_items: postgres_repositories.clone(),
            features: postgres_repositories.clone(),
            last_readings_of_gitlab: postgres_repositories.clone(),
            sync_runs: postgres_repositories,
        }
    }
}

impl FloorConfigurationRepository for PostgresRepositories {
    fn newest(&self) -> BoxFuture<'_, Result<Option<SavedFloorConfiguration>, RepositoryError>> {
        floor_configuration::newest(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn save<'a>(
        &'a self,
        floor_configuration: &'a FloorConfiguration,
    ) -> BoxFuture<'a, Result<SavedFloorConfiguration, RepositoryError>> {
        async {
            let document: String = document_of(floor_configuration);
            Ok(floor_configuration::save(&self.database, &document).await?)
        }
        .boxed()
    }
}

impl SyncedWorkItemRepository for PostgresRepositories {
    fn all(&self) -> BoxFuture<'_, Result<Vec<SyncedWorkItem>, RepositoryError>> {
        synced_work_item::all(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn begin_transaction(
        &self,
    ) -> BoxFuture<'_, Result<Box<dyn CopyOfGitlabTransaction + '_>, RepositoryError>> {
        async {
            let transaction: Box<dyn CopyOfGitlabTransaction + '_> =
                Box::new(PostgresCopyOfGitlabTransaction::begin(&self.database).await?);
            Ok(transaction)
        }
        .boxed()
    }
}

impl FeatureRepository for PostgresRepositories {
    fn all(&self) -> BoxFuture<'_, Result<Vec<Feature>, RepositoryError>> {
        feature::all(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn save_open<'a>(
        &'a self,
        open_features: &'a [Feature],
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        feature::save_open(&self.database, open_features)
            .map_err(RepositoryError::from)
            .boxed()
    }
}

impl LastReadingOfGitlabRepository for PostgresRepositories {
    fn last_reading_of<'a>(
        &'a self,
        gitlab_scope_part: &'a GitlabScopePart,
    ) -> BoxFuture<'a, Result<Option<LastReadingOfGitlab>, RepositoryError>> {
        async {
            let last_read_at: Option<DateTime<Utc>> =
                gitlab_scope_part::last_read_at(&self.database, gitlab_scope_part).await?;
            Ok(
                last_read_at.map(|last_read_at: DateTime<Utc>| LastReadingOfGitlab {
                    gitlab_scope_part: gitlab_scope_part.clone(),
                    last_read_at,
                }),
            )
        }
        .boxed()
    }

    fn save<'a>(
        &'a self,
        last_reading_of_gitlab: &'a LastReadingOfGitlab,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        gitlab_scope_part::save_last_read_at(
            &self.database,
            &last_reading_of_gitlab.gitlab_scope_part,
            last_reading_of_gitlab.last_read_at,
        )
        .map_err(RepositoryError::from)
        .boxed()
    }
}

impl SyncRunRepository for PostgresRepositories {
    fn start(&self) -> BoxFuture<'_, Result<SyncRunStart, RepositoryError>> {
        sync_run::start(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn finish_succeeded(
        &self,
        sync_run_id: i64,
        sync_counts: SyncCounts,
    ) -> BoxFuture<'_, Result<SyncRun, RepositoryError>> {
        sync_run::finish_succeeded(&self.database, sync_run_id, sync_counts)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn finish_failed<'a>(
        &'a self,
        sync_run_id: i64,
        error_message: &'a str,
    ) -> BoxFuture<'a, Result<SyncRun, RepositoryError>> {
        sync_run::finish_failed(&self.database, sync_run_id, error_message)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn fail_interrupted(&self) -> BoxFuture<'_, Result<(), RepositoryError>> {
        sync_run::fail_interrupted(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn all(&self) -> BoxFuture<'_, Result<Vec<SyncRun>, RepositoryError>> {
        sync_run::all(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn with_id(&self, sync_run_id: i64) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        sync_run::with_id(&self.database, sync_run_id)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn latest(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        sync_run::latest(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn last_succeeded(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        sync_run::last_succeeded(&self.database)
            .map_err(RepositoryError::from)
            .boxed()
    }
}
