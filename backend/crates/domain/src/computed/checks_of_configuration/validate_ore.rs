use crate::computed::floor_plan::factory_plan::FactoryPlan;

use crate::aggregates::floor_configuration::written_floor_configuration::WrittenOre;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::validated::Validated;

/// The name of the factory the ore lies in; `None` when the configuration shows no ore.
pub fn validate_ore(
    written_ore: Option<&WrittenOre>,
    factories: &[FactoryPlan],
) -> Validated<Option<String>> {
    let Some(written_ore): Option<&WrittenOre> = written_ore else {
        return Ok(None);
    };
    let ore_factory: &FactoryPlan = listed_ore_factory(written_ore.factory_name.trim(), factories)?;
    refuse_ore_in_factory_of_columns(ore_factory)?;
    Ok(Some(ore_factory.name.clone()))
}

/// The factory of the list that the ore is said to lie in.
fn listed_ore_factory<'a>(
    ore_factory_name: &str,
    factories: &'a [FactoryPlan],
) -> Validated<&'a FactoryPlan> {
    factories
        .iter()
        .find(|factory: &&FactoryPlan| factory.name == ore_factory_name)
        .ok_or_else(|| {
            vec![
                ConfigurationFault::OreInUnknownFactory {
                    factory_name: ore_factory_name.to_string(),
                }
                .at(ore_factory_place()),
            ]
        })
}

fn refuse_ore_in_factory_of_columns(ore_factory: &FactoryPlan) -> Validated<()> {
    if !ore_factory.has_columns() {
        return Ok(());
    }
    Err(vec![
        ConfigurationFault::OreInFactoryOfColumns {
            factory_name: ore_factory.name.clone(),
        }
        .at(ore_factory_place()),
    ])
}

fn ore_factory_place() -> ConfigurationPlace {
    ConfigurationPlace::section("ore").key("factory")
}

#[cfg(test)]
mod tests {
    use crate::aggregates::floor_configuration::factory_flow::FactoryFlow;

    use super::*;
    use crate::computed::checks_of_configuration::test_factory::{FactoryBuilder, factory};
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// The ore in that factory, on a floor where `Main` is a factory of rows and `From us` one of columns.
    fn validated_ore_in(factory_name: &str) -> Validated<Option<String>> {
        let written_ore: WrittenOre = WrittenOre {
            factory_name: factory_name.to_string(),
        };
        let factories: [FactoryPlan; 2] = [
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
