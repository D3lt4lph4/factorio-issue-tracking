use crate::computed::floor_plan::factory_plan::Factory;
use crate::computed::floor_plan::line_destination::LineDestination;
use crate::computed::floor_plan::line_plan::Line;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// Every line stands in a factory of the list and feeds only a line of the same one, and no factory is left without a
/// line.
pub fn validate_line_factories(lines: &[Line], factories: &[Factory]) -> Validated<()> {
    // First on its own: a misspelt factory name would also be reported as a factory without a line.
    refuse_unknown_factories(lines, factories)?;
    let factories_without_line: Vec<PlacedFault> = factories_without_line(lines, factories);
    sound_unless([factories_without_line, feeds_between_factories(lines)].concat())
}

fn refuse_unknown_factories(lines: &[Line], factories: &[Factory]) -> Validated<()> {
    let placed_faults: Vec<PlacedFault> = lines
        .iter()
        .filter(|line: &&Line| {
            !factories
                .iter()
                .any(|factory: &Factory| factory.name == line.factory_name)
        })
        .map(|line: &Line| {
            ConfigurationFault::LineInUnknownFactory {
                line_key: line.key.clone(),
                factory_name: line.factory_name.clone(),
            }
            .at(ConfigurationPlace::line(&line.key).key("factory"))
        })
        .collect();
    sound_unless(placed_faults)
}

/// Nothing would be drawn of such a factory.
fn factories_without_line(lines: &[Line], factories: &[Factory]) -> Vec<PlacedFault> {
    factories
        .iter()
        .enumerate()
        .filter(|(_, factory): &(usize, &Factory)| {
            !lines
                .iter()
                .any(|line: &Line| line.factory_name == factory.name)
        })
        .map(|(factory_index, factory): (usize, &Factory)| {
            ConfigurationFault::FactoryWithoutLine {
                factory_name: factory.name.clone(),
            }
            .at(ConfigurationPlace::section("factories").list_position(factory_index))
        })
        .collect()
}

fn feeds_between_factories(lines: &[Line]) -> Vec<PlacedFault> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for line in lines {
        if let LineDestination::Feeds {
            line_key: target_line_key,
        } = &line.destination
            && let Some(target_line) = lines
                .iter()
                .find(|other: &&Line| &other.key == target_line_key)
            && target_line.factory_name != line.factory_name
        {
            placed_faults.push(
                ConfigurationFault::FeedsAnotherFactory {
                    line_key: line.key.clone(),
                    factory_name: line.factory_name.clone(),
                    target_line_key: target_line.key.clone(),
                    target_factory_name: target_line.factory_name.clone(),
                }
                .at(ConfigurationPlace::line(&line.key).key("feeds")),
            );
        }
    }
    placed_faults
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_factory::factories_named;
    use crate::computed::checks_of_configuration::test_line::{LineBuilder, line};
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    #[test]
    fn a_line_feeding_a_line_of_its_own_factory_is_accepted() {
        let lines: [Line; 2] = [
            line("spec").in_factory("Main").feeding("dev"),
            line("dev").in_factory("Main"),
        ];
        assert!(validate_line_factories(&lines, &factories_named(&["Main"])).is_ok());
    }

    #[test]
    fn a_line_in_a_factory_that_is_not_listed_is_rejected_naming_both() {
        let lines: [Line; 2] = [
            line("dev").in_factory("Main"),
            line("support").in_factory("Clients"),
        ];
        let configuration_fault: ConfigurationFault =
            validate_line_factories(&lines, &factories_named(&["Main"])).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineInUnknownFactory { .. }
        ));
        let fault_message: String = configuration_fault.to_string();
        assert!(fault_message.contains("`support`") && fault_message.contains("`Clients`"));
    }

    #[test]
    fn a_factory_without_a_line_is_rejected_naming_it() {
        let lines: [Line; 1] = [line("dev").in_factory("Main")];
        let configuration_fault: ConfigurationFault =
            validate_line_factories(&lines, &factories_named(&["Main", "From us"])).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FactoryWithoutLine { .. }
        ));
        assert!(configuration_fault.to_string().contains("`From us`"));
    }

    #[test]
    fn a_line_feeding_a_line_of_another_factory_is_rejected_naming_both_factories() {
        let lines: [Line; 2] = [
            line("spec").in_factory("From us").feeding("dev"),
            line("dev").in_factory("Main"),
        ];
        let configuration_fault: ConfigurationFault =
            validate_line_factories(&lines, &factories_named(&["Main", "From us"])).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FeedsAnotherFactory { .. }
        ));
        let fault_message: String = configuration_fault.to_string();
        assert!(fault_message.contains("`Main`") && fault_message.contains("`From us`"));
    }
}
