use std::collections::HashMap;

use factory_domain::factory::Factory;
use factory_domain::zone::Zone;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, all_sound, sound_unless};
use crate::written_floor_configuration::WrittenFactory;

/// The factories in the order written. The name of a factory is its key, and it stands alone in its zone.
pub fn validate_factories(written_factories: &[WrittenFactory]) -> Validated<Vec<Factory>> {
    if written_factories.is_empty() {
        let factories_place = ConfigurationPlace::section("factories");
        return Err(vec![ConfigurationFault::NoFactories.at(factories_place)]);
    }
    let factories = all_sound(
        written_factories
            .iter()
            .enumerate()
            .map(|(factory_index, written_factory)| {
                validate_factory(factory_index, written_factory)
            }),
    )?;
    sound_unless([shared_names(&factories), shared_zones(&factories)].concat())?;
    Ok(factories)
}

fn validate_factory(factory_index: usize, written_factory: &WrittenFactory) -> Validated<Factory> {
    let factory_name = written_factory.name.trim();
    let mut placed_faults = vec![];
    if factory_name.is_empty() {
        placed_faults.push(
            ConfigurationFault::FactoryWithoutName {
                zone_name: written_factory.zone.clone(),
            }
            .at(factory_place(factory_index).key("name")),
        );
    }
    let Some(zone) = Zone::from_name(written_factory.zone.trim()) else {
        placed_faults.push(
            ConfigurationFault::InvalidZone {
                factory_name: factory_name.to_string(),
                zone_name: written_factory.zone.clone(),
            }
            .at(factory_place(factory_index).key("zone")),
        );
        return Err(placed_faults);
    };
    sound_unless(placed_faults)?;
    Ok(Factory {
        name: factory_name.to_string(),
        zone,
    })
}

/// `Main` and `main` count as one name: nobody would tell the two factories apart.
fn shared_names(factories: &[Factory]) -> Vec<PlacedFault> {
    let mut factory_by_lowercase_name: HashMap<String, &Factory> = HashMap::new();
    let mut placed_faults = vec![];
    for (factory_index, factory) in factories.iter().enumerate() {
        if let Some(earlier_factory) =
            factory_by_lowercase_name.insert(factory.name.to_lowercase(), factory)
        {
            placed_faults.push(
                ConfigurationFault::DuplicateFactoryName {
                    first_factory_name: earlier_factory.name.clone(),
                    second_factory_name: factory.name.clone(),
                }
                .at(factory_place(factory_index).key("name")),
            );
        }
    }
    placed_faults
}

fn shared_zones(factories: &[Factory]) -> Vec<PlacedFault> {
    let mut factory_by_zone: HashMap<Zone, &Factory> = HashMap::new();
    let mut placed_faults = vec![];
    for (factory_index, factory) in factories.iter().enumerate() {
        if let Some(earlier_factory) = factory_by_zone.insert(factory.zone, factory) {
            placed_faults.push(
                ConfigurationFault::SharedZone {
                    zone: factory.zone,
                    first_factory_name: earlier_factory.name.clone(),
                    second_factory_name: factory.name.clone(),
                }
                .at(factory_place(factory_index).key("zone")),
            );
        }
    }
    placed_faults
}

fn factory_place(factory_index: usize) -> ConfigurationPlace {
    ConfigurationPlace::section("factories").list_position(factory_index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_refused_configuration::RefusedConfiguration;

    /// A factory in the zone A1.
    fn written_factory(factory_name: &str) -> WrittenFactory {
        WrittenFactory {
            name: factory_name.to_string(),
            zone: "A1".to_string(),
        }
    }

    impl WrittenFactory {
        fn in_zone(self, zone_name: &str) -> Self {
            Self {
                zone: zone_name.to_string(),
                ..self
            }
        }
    }

    #[test]
    fn the_factories_keep_the_order_of_the_file() {
        let written_factories = [
            written_factory("Main").in_zone("B1"),
            written_factory("From us"),
        ];
        let factory_names: Vec<String> = validate_factories(&written_factories)
            .unwrap()
            .into_iter()
            .map(|factory| factory.name)
            .collect();
        assert_eq!(factory_names, ["Main", "From us"]);
    }

    #[test]
    fn a_factory_stands_in_the_zone_it_names() {
        let factories = validate_factories(&[written_factory("Main").in_zone("C2")]).unwrap();
        assert_eq!(
            factories[0].zone,
            Zone {
                column_number: 3,
                row_number: 2
            }
        );
    }

    #[test]
    fn the_spaces_around_the_name_of_a_factory_are_dropped() {
        let factories = validate_factories(&[written_factory(" Main ")]).unwrap();
        assert_eq!(factories[0].name, "Main");
    }

    #[test]
    fn a_floor_without_a_factory_is_rejected() {
        let configuration_fault = validate_factories(&[]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::NoFactories
        ));
    }

    #[test]
    fn a_factory_with_a_blank_name_is_rejected_naming_its_zone() {
        let configuration_fault =
            validate_factories(&[written_factory(" ").in_zone("B3")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FactoryWithoutName { .. }
        ));
        assert!(configuration_fault.to_string().contains("`B3`"));
    }

    #[test]
    fn two_factories_of_the_same_name_are_rejected() {
        let written_factories = [
            written_factory("Main"),
            written_factory("Main").in_zone("B1"),
        ];
        let configuration_fault = validate_factories(&written_factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateFactoryName { .. }
        ));
    }

    #[test]
    fn factory_names_differing_only_by_capitals_or_spaces_around_them_are_the_same_name() {
        let written_factories = [
            written_factory("From us"),
            written_factory(" from US ").in_zone("B1"),
        ];
        let error_message = validate_factories(&written_factories)
            .only_fault()
            .to_string();
        assert!(error_message.contains("`From us`") && error_message.contains("`from US`"));
    }

    #[test]
    fn a_zone_that_is_not_letters_then_a_number_is_rejected_naming_the_factory() {
        let configuration_fault =
            validate_factories(&[written_factory("Main").in_zone("1A")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::InvalidZone { .. }
        ));
        let error_message = configuration_fault.to_string();
        assert!(error_message.contains("`Main`") && error_message.contains("`1A`"));
    }

    #[test]
    fn two_factories_in_one_zone_are_rejected_naming_both() {
        let written_factories = [
            written_factory("Main").in_zone("B2"),
            written_factory("From us").in_zone("b2"),
        ];
        let configuration_fault = validate_factories(&written_factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::SharedZone { .. }
        ));
        let error_message = configuration_fault.to_string();
        assert!(error_message.contains("`Main`") && error_message.contains("`From us`"));
    }
}
