use factory_domain::factory::Factory;
use factory_domain::line::{Line, Shipping};

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::Validated;
use crate::written_floor_configuration::WrittenOre;

/// The name of the factory the ore lies in; `None` when the configuration shows no ore.
pub fn validate_ore(
    written_ore: Option<&WrittenOre>,
    factories: &[Factory],
    lines: &[Line],
) -> Validated<Option<String>> {
    let Some(written_ore) = written_ore else {
        return Ok(None);
    };
    let factory_place = ConfigurationPlace::section("ore").key("factory");
    let ore_factory_name = written_ore.factory_name.trim();
    if !factories
        .iter()
        .any(|factory| factory.name == ore_factory_name)
    {
        return Err(vec![
            ConfigurationFault::OreInUnknownFactory {
                factory_name: ore_factory_name.to_string(),
            }
            .at(factory_place),
        ]);
    }
    if lines
        .iter()
        .any(|line| line.factory_name == ore_factory_name && line.ships_by == Shipping::Train)
    {
        return Err(vec![
            ConfigurationFault::OreInTrainFactory {
                factory_name: ore_factory_name.to_string(),
            }
            .at(factory_place),
        ]);
    }
    Ok(Some(ore_factory_name.to_string()))
}

#[cfg(test)]
mod tests {
    use factory_domain::line::ColumnFlow;

    use super::*;
    use crate::test_factory::factories_named;
    use crate::test_line::{LineBuilder, line};
    use crate::test_refused_configuration::RefusedConfiguration;

    /// The ore in that factory, on a floor whose factory `Main` ships by rocket and `From us` by train.
    fn validated_ore_in(factory_name: &str) -> Validated<Option<String>> {
        let lines = [
            line("dev").in_factory("Main"),
            line("audits")
                .in_factory("From us")
                .shipping_by_train(ColumnFlow::Down),
        ];
        let written_ore = WrittenOre {
            factory_name: factory_name.to_string(),
        };
        validate_ore(
            Some(&written_ore),
            &factories_named(&["Main", "From us"]),
            &lines,
        )
    }

    #[test]
    fn the_ore_lies_in_the_factory_it_names() {
        assert_eq!(validated_ore_in("Main").unwrap().as_deref(), Some("Main"));
    }

    #[test]
    fn the_ore_in_a_factory_that_is_not_listed_is_rejected_naming_it() {
        let configuration_fault = validated_ore_in("Quarry").only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::OreInUnknownFactory { .. }
        ));
        assert!(configuration_fault.to_string().contains("`Quarry`"));
    }

    #[test]
    fn the_ore_in_a_factory_shipping_by_train_is_rejected_naming_it() {
        let configuration_fault = validated_ore_in("From us").only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::OreInTrainFactory { .. }
        ));
        assert!(configuration_fault.to_string().contains("`From us`"));
    }
}
