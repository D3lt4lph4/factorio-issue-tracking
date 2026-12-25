use factory_domain::factory::Factory;
use factory_domain::line::{Line, Shipping};

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::{Validated, sound_unless};

/// What the floor can draw today, not a rule of the process: the lines of one factory all ship by train and flow the
/// same way, or none ships by train.
pub fn validate_drawable_factories(lines: &[Line], factories: &[Factory]) -> Validated<()> {
    let mut placed_faults = vec![];
    for (factory_index, factory) in factories.iter().enumerate() {
        let lines_of_factory: Vec<&Line> = lines
            .iter()
            .filter(|line| line.factory_name == factory.name)
            .collect();
        // Lines shipping differently may also flow differently, which is then no fault of its own.
        let undrawable_factory = mixed_shipping(factory, &lines_of_factory)
            .or_else(|| mixed_flows(factory, &lines_of_factory));
        placed_faults.extend(undrawable_factory.map(|fault| {
            fault.at(ConfigurationPlace::section("factories").list_position(factory_index))
        }));
    }
    sound_unless(placed_faults)
}

fn mixed_shipping(factory: &Factory, lines_of_factory: &[&Line]) -> Option<ConfigurationFault> {
    let train_line = lines_of_factory
        .iter()
        .find(|line| line.ships_by == Shipping::Train)?;
    let line_without_train = lines_of_factory
        .iter()
        .find(|line| line.ships_by != Shipping::Train)?;
    Some(ConfigurationFault::FactoryMixesShipping {
        factory_name: factory.name.clone(),
        train_line_key: train_line.key.clone(),
        line_key_without_train: line_without_train.key.clone(),
    })
}

fn mixed_flows(factory: &Factory, lines_of_factory: &[&Line]) -> Option<ConfigurationFault> {
    let (first_line, later_lines) = lines_of_factory.split_first()?;
    let opposite_line = later_lines
        .iter()
        .find(|line| line.flows != first_line.flows)?;
    Some(ConfigurationFault::FactoryMixesFlows {
        factory_name: factory.name.clone(),
        first_line_key: first_line.key.clone(),
        second_line_key: opposite_line.key.clone(),
    })
}

#[cfg(test)]
mod tests {
    use factory_domain::line::ColumnFlow;

    use super::*;
    use crate::test_factory::factories_named;
    use crate::test_line::{LineBuilder, line};
    use crate::test_refused_configuration::RefusedConfiguration;

    #[test]
    fn factories_flowing_opposite_ways_are_accepted() {
        let lines = [
            line("support")
                .in_factory("From clients")
                .shipping_by_train(ColumnFlow::Up),
            line("audits")
                .in_factory("From us")
                .shipping_by_train(ColumnFlow::Down),
        ];
        let factories = factories_named(&["From clients", "From us"]);
        assert!(validate_drawable_factories(&lines, &factories).is_ok());
    }

    #[test]
    fn a_factory_where_only_some_lines_ship_by_train_is_rejected_naming_one_of_each() {
        let lines = [
            line("dev").in_factory("Main"),
            line("support")
                .in_factory("Main")
                .shipping_by_train(ColumnFlow::Down),
        ];
        let configuration_fault =
            validate_drawable_factories(&lines, &factories_named(&["Main"])).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FactoryMixesShipping { .. }
        ));
        let error_message = configuration_fault.to_string();
        assert!(error_message.contains("`dev`") && error_message.contains("`support`"));
    }

    #[test]
    fn a_factory_whose_lines_flow_opposite_ways_is_rejected_naming_one_of_each() {
        let lines = [
            line("support")
                .in_factory("From clients")
                .shipping_by_train(ColumnFlow::Up),
            line("bugs")
                .in_factory("From clients")
                .shipping_by_train(ColumnFlow::Down),
        ];
        let configuration_fault =
            validate_drawable_factories(&lines, &factories_named(&["From clients"])).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FactoryMixesFlows { .. }
        ));
        let error_message = configuration_fault.to_string();
        assert!(error_message.contains("`support`") && error_message.contains("`bugs`"));
    }
}
