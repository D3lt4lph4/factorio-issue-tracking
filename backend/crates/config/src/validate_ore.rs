use factory_domain::factory::Factory;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::Validated;
use crate::written_floor_configuration::WrittenOre;

/// The name of the factory the ore lies in; `None` when the configuration shows no ore.
pub fn validate_ore(
    written_ore: Option<&WrittenOre>,
    factories: &[Factory],
) -> Validated<Option<String>> {
    let Some(written_ore): Option<&WrittenOre> = written_ore else {
        return Ok(None);
    };
    let factory_place: ConfigurationPlace = ConfigurationPlace::section("ore").key("factory");
    let ore_factory_name: &str = written_ore.factory_name.trim();
    let Some(ore_factory): Option<&Factory> = factories
        .iter()
        .find(|factory| factory.name == ore_factory_name)
    else {
        return Err(vec![
            ConfigurationFault::OreInUnknownFactory {
                factory_name: ore_factory_name.to_string(),
            }
            .at(factory_place),
        ]);
    };
    if ore_factory.has_columns() {
        return Err(vec![
            ConfigurationFault::OreInFactoryOfColumns {
                factory_name: ore_factory_name.to_string(),
            }
            .at(factory_place),
        ]);
    }
    Ok(Some(ore_factory_name.to_string()))
}

#[cfg(test)]
mod tests {
    use factory_domain::factory_flow::FactoryFlow;

    use super::*;
    use crate::test_factory::{FactoryBuilder, factory};
    use crate::test_refused_configuration::RefusedConfiguration;

    /// The ore in that factory, on a floor where `Main` is a factory of rows and `From us` one of columns.
    fn validated_ore_in(factory_name: &str) -> Validated<Option<String>> {
        let written_ore: WrittenOre = WrittenOre {
            factory_name: factory_name.to_string(),
        };
        let factories: [Factory; 2] = [
            factory("Main"),
            factory("From us").flowing(FactoryFlow::Down),
        ];
        validate_ore(Some(&written_ore), &factories)
    }

    #[test]
    fn the_ore_lies_in_the_factory_it_names() {
        assert_eq!(validated_ore_in("Main").unwrap().as_deref(), Some("Main"));
    }

    #[test]
    fn the_ore_in_a_factory_that_is_not_listed_is_rejected_naming_it() {
        let configuration_fault: ConfigurationFault = validated_ore_in("Quarry").only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::OreInUnknownFactory { .. }
        ));
        assert!(configuration_fault.to_string().contains("`Quarry`"));
    }

    #[test]
    fn the_ore_in_a_factory_of_columns_is_rejected_naming_it() {
        let configuration_fault: ConfigurationFault = validated_ore_in("From us").only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::OreInFactoryOfColumns { .. }
        ));
        assert!(configuration_fault.to_string().contains("`From us`"));
    }
}
