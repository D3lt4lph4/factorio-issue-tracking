use factory_domain::factory::Factory;
use factory_domain::line::{Line, Shipping};

use crate::error::ConfigError;

/// What the floor can draw today, not a rule of the process: the lines of one factory all ship by train and flow the
/// same way, or none ships by train.
pub fn validate_drawable_factories(
    lines: &[Line],
    factories: &[Factory],
) -> Result<(), ConfigError> {
    for factory in factories {
        let lines_of_factory: Vec<&Line> = lines
            .iter()
            .filter(|line| line.factory_name == factory.name)
            .collect();
        refuse_mixed_shipping(factory, &lines_of_factory)?;
        refuse_mixed_flows(factory, &lines_of_factory)?;
    }
    Ok(())
}

fn refuse_mixed_shipping(factory: &Factory, lines_of_factory: &[&Line]) -> Result<(), ConfigError> {
    let train_line = lines_of_factory
        .iter()
        .find(|line| line.ships_by == Shipping::Train);
    let line_without_train = lines_of_factory
        .iter()
        .find(|line| line.ships_by != Shipping::Train);
    if let (Some(train_line), Some(line_without_train)) = (train_line, line_without_train) {
        return Err(ConfigError::FactoryMixesShipping {
            factory_name: factory.name.clone(),
            train_line_key: train_line.key.clone(),
            line_key_without_train: line_without_train.key.clone(),
        });
    }
    Ok(())
}

fn refuse_mixed_flows(factory: &Factory, lines_of_factory: &[&Line]) -> Result<(), ConfigError> {
    let Some((first_line, later_lines)) = lines_of_factory.split_first() else {
        return Ok(());
    };
    if let Some(opposite_line) = later_lines
        .iter()
        .find(|line| line.flows != first_line.flows)
    {
        return Err(ConfigError::FactoryMixesFlows {
            factory_name: factory.name.clone(),
            first_line_key: first_line.key.clone(),
            second_line_key: opposite_line.key.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use factory_domain::line::ColumnFlow;

    use super::*;
    use crate::test_factory::factories_named;
    use crate::test_line::{LineBuilder, line};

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
        let config_error =
            validate_drawable_factories(&lines, &factories_named(&["Main"])).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::FactoryMixesShipping { .. }
        ));
        let error_message = config_error.to_string();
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
        let config_error =
            validate_drawable_factories(&lines, &factories_named(&["From clients"])).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::FactoryMixesFlows { .. }
        ));
        let error_message = config_error.to_string();
        assert!(error_message.contains("`support`") && error_message.contains("`bugs`"));
    }
}
