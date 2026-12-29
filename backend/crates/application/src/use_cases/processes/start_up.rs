mod show_sample_work_items;
pub mod start_up_process_error;
pub mod stored_or_imported_configuration;
#[cfg(test)]
mod test_fakes;

use crate::configuration_in_force::ConfigurationInForce;
use crate::ports::machine::clock::Clock;
use crate::ports::machine::first_configuration_file::FirstConfigurationFile;
use crate::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use crate::ports::sample_work_items::SampleWorkItems;
use crate::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::PortsOfSampleWorkItems;
use crate::use_cases::commands::sync_runs::fail_interrupted_sync_runs::fail_interrupted_sync_runs;
use crate::use_cases::processes::start_up::show_sample_work_items::show_sample_work_items;
use crate::use_cases::processes::start_up::start_up_process_error::StartUpProcessError;
use crate::use_cases::processes::start_up::stored_or_imported_configuration::stored_or_imported_configuration;

/// What the start of the program reads and changes.
pub struct PortsOfStartUp<'a> {
    pub sync_runs: &'a dyn SyncRunRepository,
    pub first_configuration_file: &'a dyn FirstConfigurationFile,
    pub floor_configurations: &'a dyn FloorConfigurationRepository,
    pub sample_work_items: &'a dyn SampleWorkItems,
    pub synced_work_items: &'a dyn SyncedWorkItemRepository,
    pub clock: &'a dyn Clock,
}

/// What is done before the program serves, in this order; a stored configuration with a fault stops it. The first sync is
/// not part of it: it is asked for once the program is put together, and performed in the background.
pub async fn start_up(
    ports_of_start_up: PortsOfStartUp<'_>,
    fills_with_sample_work_items: bool,
) -> Result<(), StartUpProcessError> {
    let PortsOfStartUp {
        sync_runs,
        first_configuration_file,
        floor_configurations,
        sample_work_items,
        synced_work_items,
        clock,
    }: PortsOfStartUp<'_> = ports_of_start_up;
    // No sync run is left `running` by a program that stopped.
    fail_interrupted_sync_runs(sync_runs)
        .await
        .map_err(StartUpProcessError::InterruptedSyncRuns)?;
    let ConfigurationInForce { floor_plan, .. }: ConfigurationInForce =
        stored_or_imported_configuration(first_configuration_file, floor_configurations).await?;
    if fills_with_sample_work_items {
        let ports_of_sample_work_items: PortsOfSampleWorkItems<'_> = PortsOfSampleWorkItems {
            sample_work_items,
            synced_work_items,
            clock,
        };
        show_sample_work_items(ports_of_sample_work_items, &floor_plan)
            .await
            .map_err(StartUpProcessError::SampleWorkItems)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::use_cases::processes::start_up::test_fakes::{FakeProgramStart, StartUpCall};

    use super::*;

    const SAMPLE_WORK_ITEMS_ASKED_FOR: bool = true;
    const NO_SAMPLE_WORK_ITEMS_ASKED_FOR: bool = false;

    /// The calls a start made of its ports, in their order.
    async fn calls_of_start_up(
        fake_program_start: &FakeProgramStart,
        fills_with_sample_work_items: bool,
    ) -> Vec<StartUpCall> {
        start_up(fake_program_start.ports(), fills_with_sample_work_items)
            .await
            .unwrap();
        fake_program_start.calls()
    }

    #[tokio::test]
    async fn interrupted_sync_runs_are_failed_before_the_configuration_is_taken() {
        let calls: Vec<StartUpCall> = calls_of_start_up(
            &FakeProgramStart::with_a_stored_configuration(),
            NO_SAMPLE_WORK_ITEMS_ASKED_FOR,
        )
        .await;
        assert_eq!(
            calls,
            [
                StartUpCall::FailInterruptedSyncRuns,
                StartUpCall::LoadNewestConfiguration
            ]
        );
    }

    #[tokio::test]
    async fn a_start_that_cannot_fail_the_interrupted_sync_runs_goes_no_further() {
        let fake_program_start: FakeProgramStart = FakeProgramStart {
            fails_to_fail_interrupted_sync_runs: true,
            ..FakeProgramStart::with_a_stored_configuration()
        };
        let start_up_outcome: Result<(), StartUpProcessError> =
            start_up(fake_program_start.ports(), SAMPLE_WORK_ITEMS_ASKED_FOR).await;
        assert!(matches!(
            start_up_outcome,
            Err(StartUpProcessError::InterruptedSyncRuns(_))
        ));
        assert_eq!(
            fake_program_start.calls(),
            [StartUpCall::FailInterruptedSyncRuns]
        );
    }

    #[tokio::test]
    async fn a_database_without_a_configuration_stores_the_one_of_the_file() {
        let calls: Vec<StartUpCall> = calls_of_start_up(
            &FakeProgramStart::without_a_stored_configuration(),
            NO_SAMPLE_WORK_ITEMS_ASKED_FOR,
        )
        .await;
        assert_eq!(
            calls,
            [
                StartUpCall::FailInterruptedSyncRuns,
                StartUpCall::LoadNewestConfiguration,
                StartUpCall::ReadConfigurationFile,
                StartUpCall::SaveConfiguration
            ]
        );
    }

    #[tokio::test]
    async fn sample_work_items_asked_for_are_made_up_once_the_configuration_is_taken() {
        let calls: Vec<StartUpCall> = calls_of_start_up(
            &FakeProgramStart::with_a_stored_configuration(),
            SAMPLE_WORK_ITEMS_ASKED_FOR,
        )
        .await;
        assert_eq!(
            calls,
            [
                StartUpCall::FailInterruptedSyncRuns,
                StartUpCall::LoadNewestConfiguration,
                StartUpCall::MakeUpSampleWorkItems,
                StartUpCall::FillWithSampleWorkItems
            ]
        );
    }

    #[tokio::test]
    async fn a_start_on_a_stored_configuration_with_a_fault_stops_and_tells_the_fault() {
        let fake_program_start: FakeProgramStart =
            FakeProgramStart::with_a_faulty_stored_configuration();
        let start_up_process_error: StartUpProcessError =
            start_up(fake_program_start.ports(), SAMPLE_WORK_ITEMS_ASKED_FOR)
                .await
                .unwrap_err();
        assert_eq!(
            start_up_process_error.to_string(),
            "the stored configuration 1, saved on 2026-12-01 00:00 UTC, has faults:\n\
             - lines.development.steps[0].place_count: step `Doing` of line `development` has place_count = 0; \
             place_count must be at least 1"
        );
    }

    #[tokio::test]
    async fn a_start_on_a_stored_configuration_with_a_fault_makes_up_no_work_item() {
        let fake_program_start: FakeProgramStart =
            FakeProgramStart::with_a_faulty_stored_configuration();
        let start_up_outcome: Result<(), StartUpProcessError> =
            start_up(fake_program_start.ports(), SAMPLE_WORK_ITEMS_ASKED_FOR).await;
        assert!(start_up_outcome.is_err());
        assert_eq!(
            fake_program_start.calls(),
            [
                StartUpCall::FailInterruptedSyncRuns,
                StartUpCall::LoadNewestConfiguration
            ]
        );
    }
}
