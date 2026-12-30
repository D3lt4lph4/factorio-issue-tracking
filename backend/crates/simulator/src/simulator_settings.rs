//! What the binary is started with, read from its flags and its environment.

mod given_flags;
mod simulator_flag;

use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

use crate::rules::starting_world::starting_size::StartingSize;
use crate::simulator_settings::given_flags::GivenFlags;
use crate::simulator_settings::simulator_flag::SimulatorFlag;

/// This machine only: a container, which others must reach, sets another.
const DEFAULT_LISTENING_ADDRESS: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const DEFAULT_PORT: u16 = 8710;
const DEFAULT_SEED: u64 = 1;
const DEFAULT_ADVANCE_EVERY_SECONDS: u64 = 30;
/// The configuration of the repository, as seen from `backend`.
const DEFAULT_FLOOR_CONFIGURATION_PATH: &str = "../factory.yaml";

/// What the binary is started with: each setting comes from its flag, else from its environment variable, else from its default.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulatorSettings {
    /// The address of this machine on which calls are accepted.
    pub listening_address: IpAddr,
    pub port: u16,
    pub seed: u64,
    /// 0 turns the timer off; the world then advances only on `POST /simulator/advance`.
    pub advance_every_seconds: u64,
    /// The database of the back end, whose stored configuration is simulated; `None` simulates the file.
    pub database_url: Option<String>,
    /// Read only without a database, or when the stored configuration cannot be used.
    pub floor_configuration_path: PathBuf,
    pub starting_size: StartingSize,
}

/// Reads the settings from the command-line arguments (`--flag value` or `--flag=value`) and the environment.
pub fn read_settings(
    command_line: &[String],
    environment: impl Fn(&str) -> Option<String>,
) -> Result<SimulatorSettings, String> {
    let given_flags = GivenFlags::read(command_line, environment)?;
    let floor_configuration_path: PathBuf = given_flags
        .text_of(SimulatorFlag::Config)
        .map_or_else(|| DEFAULT_FLOOR_CONFIGURATION_PATH.into(), PathBuf::from);
    Ok(SimulatorSettings {
        listening_address: given_flags
            .ip_address_of(SimulatorFlag::ListeningAddress, DEFAULT_LISTENING_ADDRESS)?,
        port: given_flags.number_of(SimulatorFlag::Port, DEFAULT_PORT)?,
        seed: given_flags.number_of(SimulatorFlag::Seed, DEFAULT_SEED)?,
        advance_every_seconds: given_flags.number_of(
            SimulatorFlag::AdvanceEverySeconds,
            DEFAULT_ADVANCE_EVERY_SECONDS,
        )?,
        database_url: given_flags.text_of(SimulatorFlag::DatabaseUrl),
        floor_configuration_path,
        starting_size: read_starting_size(&given_flags)?,
    })
}

fn read_starting_size(
    given_flags: &GivenFlags<impl Fn(&str) -> Option<String>>,
) -> Result<StartingSize, String> {
    let default_starting_size: StartingSize = StartingSize::default();
    Ok(StartingSize {
        open_issue_count_per_feeding_line: given_flags.number_of(
            SimulatorFlag::OpenWorkItemsPerFeedingLine,
            default_starting_size.open_issue_count_per_feeding_line,
        )?,
        stored_issue_count: given_flags.number_of(
            SimulatorFlag::StoredWorkItems,
            default_starting_size.stored_issue_count,
        )?,
        closed_issue_count_per_line: given_flags.number_of(
            SimulatorFlag::ClosedWorkItemsPerLine,
            default_starting_size.closed_issue_count_per_line,
        )?,
        feature_count: given_flags
            .number_of(SimulatorFlag::Features, default_starting_size.feature_count)?,
        history_days: given_flags.number_of(
            SimulatorFlag::HistoryDays,
            default_starting_size.history_days,
        )?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_from_flags(arguments: &[&str]) -> Result<SimulatorSettings, String> {
        read_settings(&command_line(arguments), |_: &str| None)
    }

    fn command_line(arguments: &[&str]) -> Vec<String> {
        arguments
            .iter()
            .map(|argument: &&str| argument.to_string())
            .collect()
    }

    /// Every setting given a number of its own, 11 to 18 in the order of the flags, an address, a database and a path.
    fn settings_all_given() -> SimulatorSettings {
        SimulatorSettings {
            listening_address: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            port: 11,
            seed: 12,
            advance_every_seconds: 13,
            database_url: Some("postgres://other".to_string()),
            floor_configuration_path: PathBuf::from("other.yaml"),
            starting_size: StartingSize {
                open_issue_count_per_feeding_line: 14,
                stored_issue_count: 15,
                closed_issue_count_per_line: 16,
                feature_count: 17,
                history_days: 18,
            },
        }
    }

    #[test]
    fn defaults_apply_without_flags_or_environment() {
        let default_simulator_settings: SimulatorSettings = SimulatorSettings {
            listening_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 8710,
            seed: 1,
            advance_every_seconds: 30,
            database_url: None,
            floor_configuration_path: PathBuf::from("../factory.yaml"),
            starting_size: StartingSize {
                open_issue_count_per_feeding_line: 20,
                stored_issue_count: 300,
                closed_issue_count_per_line: 25,
                feature_count: 6,
                history_days: 60,
            },
        };
        assert_eq!(settings_from_flags(&[]), Ok(default_simulator_settings));
    }

    #[test]
    fn every_flag_sets_its_setting() {
        let settings: Result<SimulatorSettings, String> = settings_from_flags(&[
            "--listening-address=0.0.0.0",
            "--port=11",
            "--seed=12",
            "--advance-every-seconds=13",
            "--config=other.yaml",
            "--database-url=postgres://other",
            "--open-work-items-per-feeding-line=14",
            "--stored-work-items=15",
            "--closed-work-items-per-line=16",
            "--features=17",
            "--history-days=18",
        ]);
        assert_eq!(settings, Ok(settings_all_given()));
    }

    #[test]
    fn every_environment_variable_sets_its_setting() {
        let settings: Result<SimulatorSettings, String> =
            read_settings(&[], |variable_name: &str| {
                let given_text: &str = match variable_name {
                    "SIMULATOR_LISTENING_ADDRESS" => "0.0.0.0",
                    "SIMULATOR_PORT" => "11",
                    "SIMULATOR_SEED" => "12",
                    "SIMULATOR_ADVANCE_EVERY_SECONDS" => "13",
                    "FACTORY_CONFIG" => "other.yaml",
                    "DATABASE_URL" => "postgres://other",
                    "SIMULATOR_OPEN_WORK_ITEMS_PER_FEEDING_LINE" => "14",
                    "SIMULATOR_STORED_WORK_ITEMS" => "15",
                    "SIMULATOR_CLOSED_WORK_ITEMS_PER_LINE" => "16",
                    "SIMULATOR_FEATURES" => "17",
                    "SIMULATOR_HISTORY_DAYS" => "18",
                    _ => return None,
                };
                Some(given_text.to_string())
            });
        assert_eq!(settings, Ok(settings_all_given()));
    }

    #[test]
    fn a_flag_may_be_followed_by_its_value() {
        let settings: SimulatorSettings = settings_from_flags(&["--port", "9000"]).unwrap();
        assert_eq!(settings.port, 9000);
    }

    #[test]
    fn an_advance_every_0_seconds_is_accepted() {
        let settings: SimulatorSettings =
            settings_from_flags(&["--advance-every-seconds=0"]).unwrap();
        assert_eq!(settings.advance_every_seconds, 0);
    }

    #[test]
    fn a_flag_beats_the_environment() {
        let seed_in_flag: u64 = 7;
        let seed_in_environment: u64 = 5;
        let settings: Result<SimulatorSettings, String> = read_settings(
            &command_line(&[&format!("--seed={seed_in_flag}")]),
            |variable_name: &str| {
                (variable_name == "SIMULATOR_SEED").then(|| seed_in_environment.to_string())
            },
        );
        assert_eq!(settings.unwrap().seed, seed_in_flag);
    }

    #[test]
    fn an_empty_environment_variable_counts_as_not_given() {
        let settings: Result<SimulatorSettings, String> =
            read_settings(&[], |_: &str| Some(String::new()));
        assert_eq!(settings, settings_from_flags(&[]));
    }

    #[test]
    fn an_unknown_flag_is_refused_naming_it() {
        let error_message: String = settings_from_flags(&["--bogus"]).unwrap_err();
        assert!(error_message.contains("--bogus"), "{error_message}");
    }

    #[test]
    fn a_flag_without_a_value_is_refused() {
        let error_message: String = settings_from_flags(&["--port"]).unwrap_err();
        assert_eq!(error_message, "`--port` needs a value");
    }

    #[test]
    fn a_name_in_place_of_an_address_is_refused() {
        let error_message: String =
            settings_from_flags(&["--listening-address", "localhost"]).unwrap_err();
        assert_eq!(
            error_message,
            "`--listening-address` must be an IP address, not `localhost`"
        );
    }

    #[test]
    fn a_text_in_place_of_a_number_is_refused() {
        let error_message: String = settings_from_flags(&["--port", "x"]).unwrap_err();
        assert_eq!(error_message, "`--port` must be a whole number, not `x`");
    }
}
