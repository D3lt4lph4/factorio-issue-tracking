//! Every port of a start in one fake that keeps the order of the calls, for the tests of the start-up.

use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_floor_configuration_document::json_document::written_in_document;
use futures::future::{BoxFuture, FutureExt};

use crate::ports::machine::clock::Clock;
use crate::ports::machine::first_configuration_file::FirstConfigurationFile;
use crate::ports::machine::first_configuration_file_error::FirstConfigurationFileError;
use crate::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::{SyncRunRepository, SyncRunStart};
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use crate::ports::sample_work_items::SampleWorkItems;
use crate::use_cases::processes::start_up::PortsOfStartUp;

const SOUND_DOCUMENT: &str = r#"{
    "features": { "source": "epic" },
    "factories": [{ "name": "Main", "zone": "A1" }],
    "lines": { "development": {
        "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released",
        "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1 }]
    } }
}"#;

/// What a start asked of the outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StartUpCall {
    FailInterruptedSyncRuns,
    LoadNewestConfiguration,
    ReadConfigurationFile,
    SaveConfiguration,
    LookForSyncedWorkItems,
    MakeUpSampleWorkItems,
}

/// A database without work items, a `factory.yaml` that passes the checks, and what a start asked of them.
pub struct FakeProgramStart {
    pub stored_document: Option<String>,
    pub fails_to_fail_interrupted_sync_runs: bool,
    pub noted_calls: Mutex<Vec<StartUpCall>>,
}

impl FakeProgramStart {
    pub fn without_a_stored_configuration() -> Self {
        Self {
            stored_document: None,
            fails_to_fail_interrupted_sync_runs: false,
            noted_calls: Mutex::default(),
        }
    }

    pub fn with_a_stored_configuration() -> Self {
        Self {
            stored_document: Some(SOUND_DOCUMENT.to_string()),
            ..Self::without_a_stored_configuration()
        }
    }

    /// Its source of features is one the checks do not know.
    pub fn with_a_faulty_stored_configuration() -> Self {
        Self {
            stored_document: Some(SOUND_DOCUMENT.replace("\"epic\"", "\"tarot\"")),
            ..Self::without_a_stored_configuration()
        }
    }

    pub fn ports(&self) -> PortsOfStartUp<'_> {
        PortsOfStartUp {
            sync_runs: self,
            first_configuration_file: self,
            floor_configurations: self,
            sample_work_items: self,
            synced_work_items: self,
            clock: self,
        }
    }

    pub fn calls(&self) -> Vec<StartUpCall> {
        self.noted_calls.lock().unwrap().clone()
    }

    fn note(&self, start_up_call: StartUpCall) {
        self.noted_calls.lock().unwrap().push(start_up_call);
    }
}

fn saved_configuration(document: &str) -> SavedFloorConfiguration {
    SavedFloorConfiguration {
        id: 1,
        saved_at: Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap(),
        document: document.to_string(),
        written_floor_configuration: written_in_document(document),
    }
}

impl SyncRunRepository for FakeProgramStart {
    fn fail_interrupted(&self) -> BoxFuture<'_, Result<(), RepositoryError>> {
        async {
            self.note(StartUpCall::FailInterruptedSyncRuns);
            if self.fails_to_fail_interrupted_sync_runs {
                return Err(RepositoryError::new("the database is gone"));
            }
            Ok(())
        }
        .boxed()
    }

    fn start(&self) -> BoxFuture<'_, Result<SyncRunStart, RepositoryError>> {
        unimplemented!("a start-up never asks for it")
    }

    fn finish_succeeded(
        &self,
        _sync_run_id: i64,
        _sync_counts: SyncCounts,
    ) -> BoxFuture<'_, Result<SyncRun, RepositoryError>> {
        unimplemented!("a start-up never asks for it")
    }

    fn finish_failed<'a>(
        &'a self,
        _sync_run_id: i64,
        _error_message: &'a str,
    ) -> BoxFuture<'a, Result<SyncRun, RepositoryError>> {
        unimplemented!("a start-up never asks for it")
    }

    fn latest(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        unimplemented!("a start-up never asks for it")
    }

    fn last_succeeded(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        unimplemented!("a start-up never asks for it")
    }
}

impl FloorConfigurationRepository for FakeProgramStart {
    fn newest(&self) -> BoxFuture<'_, Result<Option<SavedFloorConfiguration>, RepositoryError>> {
        async {
            self.note(StartUpCall::LoadNewestConfiguration);
            Ok(self.stored_document.as_deref().map(saved_configuration))
        }
        .boxed()
    }

    fn save<'a>(
        &'a self,
        _written_floor_configuration: &'a WrittenFloorConfiguration,
    ) -> BoxFuture<'a, Result<SavedFloorConfiguration, RepositoryError>> {
        async {
            self.note(StartUpCall::SaveConfiguration);
            Ok(saved_configuration(SOUND_DOCUMENT))
        }
        .boxed()
    }
}

impl FirstConfigurationFile for FakeProgramStart {
    fn path(&self) -> &Path {
        Path::new("factory.yaml")
    }

    fn written_floor_configuration(
        &self,
    ) -> Result<WrittenFloorConfiguration, FirstConfigurationFileError> {
        self.note(StartUpCall::ReadConfigurationFile);
        Ok(written_in_document(SOUND_DOCUMENT).unwrap())
    }
}

impl SyncedWorkItemRepository for FakeProgramStart {
    fn is_empty(&self) -> BoxFuture<'_, Result<bool, RepositoryError>> {
        async {
            self.note(StartUpCall::LookForSyncedWorkItems);
            Ok(true)
        }
        .boxed()
    }

    fn save<'a>(
        &'a self,
        _synced_work_item: &'a SyncedWorkItem,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        unimplemented!("no sample work item is made up by this fake")
    }

    fn synced_floor(&self) -> BoxFuture<'_, Result<SyncedFloor, RepositoryError>> {
        unimplemented!("a start-up never asks for it")
    }
}

impl SampleWorkItems for FakeProgramStart {
    fn made_up_for(
        &self,
        _floor_configuration: &FloorPlan,
        _now: DateTime<Utc>,
    ) -> Vec<SyncedWorkItem> {
        self.note(StartUpCall::MakeUpSampleWorkItems);
        vec![]
    }
}

impl Clock for FakeProgramStart {
    fn now(&self) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, 8, 0, 0).unwrap()
    }
}
