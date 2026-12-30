use std::net::{AddrParseError, IpAddr};
use std::slice::Iter;
use std::str::FromStr;

use crate::simulator_settings::simulator_flag::SimulatorFlag;

/// What the simulator was given on the command line and in the environment.
pub struct GivenFlags<Environment> {
    /// In the order of the command line; of a flag given twice, the last one counts.
    command_line_flags: Vec<CommandLineFlag>,
    environment: Environment,
}

struct CommandLineFlag {
    simulator_flag: SimulatorFlag,
    given_text: String,
}

impl<Environment: Fn(&str) -> Option<String>> GivenFlags<Environment> {
    /// Reads `--flag text` and `--flag=text`; `environment` gives the text of a variable by its name.
    pub fn read(command_line: &[String], environment: Environment) -> Result<Self, String> {
        let mut command_line_flags: Vec<CommandLineFlag> = Vec::new();
        let mut remaining_arguments: Iter<'_, String> = command_line.iter();
        while let Some(argument) = remaining_arguments.next() {
            let (flag_name, text_after_equals_sign): (&str, Option<&str>) =
                match argument.split_once('=') {
                    Some((flag_name, given_text)) => (flag_name, Some(given_text)),
                    None => (argument.as_str(), None),
                };
            let simulator_flag: SimulatorFlag = simulator_flag_named(flag_name)?;
            let given_text: &str = text_after_equals_sign
                .or_else(|| remaining_arguments.next().map(String::as_str))
                .ok_or_else(|| format!("`{flag_name}` needs a value"))?;
            command_line_flags.push(CommandLineFlag {
                simulator_flag,
                given_text: given_text.to_string(),
            });
        }
        Ok(Self {
            command_line_flags,
            environment,
        })
    }

    /// The text given for a flag; an empty environment variable counts as not given.
    pub fn text_of(&self, simulator_flag: SimulatorFlag) -> Option<String> {
        self.command_line_flags
            .iter()
            .rev()
            .find(|command_line_flag: &&CommandLineFlag| {
                command_line_flag.simulator_flag == simulator_flag
            })
            .map(|command_line_flag: &CommandLineFlag| command_line_flag.given_text.clone())
            .or_else(|| {
                (self.environment)(simulator_flag.environment_variable())
                    .filter(|given_text: &String| !given_text.is_empty())
            })
    }

    pub fn ip_address_of(
        &self,
        simulator_flag: SimulatorFlag,
        default_ip_address: IpAddr,
    ) -> Result<IpAddr, String> {
        match self.text_of(simulator_flag) {
            None => Ok(default_ip_address),
            Some(given_text) => given_text.parse().map_err(|_: AddrParseError| {
                format!(
                    "`{}` must be an IP address, not `{given_text}`",
                    simulator_flag.flag_name()
                )
            }),
        }
    }

    pub fn number_of<Number: FromStr>(
        &self,
        simulator_flag: SimulatorFlag,
        default_number: Number,
    ) -> Result<Number, String> {
        match self.text_of(simulator_flag) {
            None => Ok(default_number),
            Some(given_text) => given_text.parse().map_err(|_: Number::Err| {
                format!(
                    "`{}` must be a whole number, not `{given_text}`",
                    simulator_flag.flag_name()
                )
            }),
        }
    }
}

fn simulator_flag_named(flag_name: &str) -> Result<SimulatorFlag, String> {
    SimulatorFlag::ALL
        .into_iter()
        .find(|simulator_flag: &SimulatorFlag| simulator_flag.flag_name() == flag_name)
        .ok_or_else(|| {
            let known_flag_names: [&str; 11] =
                SimulatorFlag::ALL.map(|simulator_flag: SimulatorFlag| simulator_flag.flag_name());
            format!(
                "unknown argument `{flag_name}`; flags are {}",
                known_flag_names.join(", ")
            )
        })
}
