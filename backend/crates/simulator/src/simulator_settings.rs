use std::path::PathBuf;
use std::str::FromStr;

use crate::rules::starting_world::StartingSize;

/// What the binary is started with: each value comes from its flag, else from its environment variable, else from its default.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulatorSettings {
    pub port: u16,
    pub seed: u64,
    /// 0 turns the timer off; the world then advances only on `POST /simulator/advance`.
    pub advance_every_seconds: u64,
    pub factory_config: PathBuf,
    pub size: StartingSize,
}

const FLAGS: [(&str, &str); 9] = [
    ("--port", "SIMULATOR_PORT"),
    ("--seed", "SIMULATOR_SEED"),
    ("--advance-every-seconds", "SIMULATOR_ADVANCE_EVERY_SECONDS"),
    ("--config", "FACTORY_CONFIG"),
    (
        "--open-items-per-feeding-line",
        "SIMULATOR_OPEN_ITEMS_PER_FEEDING_LINE",
    ),
    ("--stored-items", "SIMULATOR_STORED_ITEMS"),
    ("--closed-items-per-line", "SIMULATOR_CLOSED_ITEMS_PER_LINE"),
    ("--features", "SIMULATOR_FEATURES"),
    ("--history-days", "SIMULATOR_HISTORY_DAYS"),
];

/// Reads the settings from the command-line arguments (`--flag value` or `--flag=value`) and the environment.
pub fn read_settings(
    args: &[String],
    environment: impl Fn(&str) -> Option<String>,
) -> Result<SimulatorSettings, String> {
    let mut flags: Vec<(String, String)> = Vec::new();
    let mut remaining = args.iter();
    while let Some(argument) = remaining.next() {
        let (flag, inline_value) = match argument.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (argument.as_str(), None),
        };
        if !FLAGS.iter().any(|(known, _)| *known == flag) {
            return Err(format!(
                "unknown argument `{argument}`; flags are {}",
                FLAGS.map(|(flag, _)| flag).join(", ")
            ));
        }
        let value = match inline_value {
            Some(value) => value,
            None => remaining
                .next()
                .cloned()
                .ok_or_else(|| format!("`{flag}` needs a value"))?,
        };
        flags.push((flag.to_string(), value));
    }
    let text = |flag: &str| -> Option<String> {
        let environment_name = FLAGS.iter().find(|(known, _)| *known == flag)?.1;
        flags
            .iter()
            .rev()
            .find(|(given, _)| given == flag)
            .map(|(_, value)| value.clone())
            .or_else(|| environment(environment_name).filter(|value| !value.is_empty()))
    };
    fn number<T: FromStr>(
        text: &dyn Fn(&str) -> Option<String>,
        flag: &str,
        default: T,
    ) -> Result<T, String> {
        match text(flag) {
            None => Ok(default),
            Some(value) => value
                .parse()
                .map_err(|_| format!("`{flag}` must be a whole number, not `{value}`")),
        }
    }
    let defaults = StartingSize::default();
    Ok(SimulatorSettings {
        port: number(&text, "--port", 8710)?,
        seed: number(&text, "--seed", 1)?,
        advance_every_seconds: number(&text, "--advance-every-seconds", 30)?,
        factory_config: text("--config")
            .map_or_else(|| PathBuf::from("../factory.yaml"), PathBuf::from),
        size: StartingSize {
            open_items_per_feeding_line: number(
                &text,
                "--open-items-per-feeding-line",
                defaults.open_items_per_feeding_line,
            )?,
            stored_items: number(&text, "--stored-items", defaults.stored_items)?,
            closed_items_per_line: number(
                &text,
                "--closed-items-per-line",
                defaults.closed_items_per_line,
            )?,
            features: number(&text, "--features", defaults.features)?,
            history_days: number(&text, "--history-days", defaults.history_days)?,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn defaults_apply_without_flags_or_environment() {
        let settings = read_settings(&[], |_| None).unwrap();
        assert_eq!(
            (settings.port, settings.seed, settings.advance_every_seconds),
            (8710, 1, 30)
        );
        assert_eq!(settings.size, StartingSize::default());
    }

    #[test]
    fn a_flag_beats_the_environment_which_beats_the_default() {
        let environment = |name: &str| match name {
            "SIMULATOR_PORT" => Some("9000".to_string()),
            "SIMULATOR_SEED" => Some("5".to_string()),
            "FACTORY_CONFIG" => Some("x.yaml".to_string()),
            _ => None,
        };
        let settings = read_settings(
            &args(&[
                "--seed=7",
                "--advance-every-seconds",
                "0",
                "--stored-items",
                "12",
            ]),
            environment,
        )
        .unwrap();
        assert_eq!(settings.port, 9000);
        assert_eq!(settings.seed, 7);
        assert_eq!(settings.advance_every_seconds, 0);
        assert_eq!(settings.size.stored_items, 12);
        assert_eq!(settings.factory_config, PathBuf::from("x.yaml"));
    }

    #[test]
    fn unknown_flags_and_bad_numbers_are_explained() {
        assert!(
            read_settings(&args(&["--bogus"]), |_| None)
                .unwrap_err()
                .contains("--bogus")
        );
        assert!(
            read_settings(&args(&["--port"]), |_| None)
                .unwrap_err()
                .contains("needs a value")
        );
        assert!(
            read_settings(&args(&["--port", "x"]), |_| None)
                .unwrap_err()
                .contains("whole number")
        );
    }
}
