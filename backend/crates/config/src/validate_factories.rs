use std::collections::HashMap;

use factory_domain::factory::Factory;
use factory_domain::zone::Zone;

use crate::error::ConfigError;
use crate::floor_configuration_file::FactoryFile;

/// The factories in file order. The name of a factory is its key, and it stands alone in its zone.
pub fn validate_factories(factory_files: &[FactoryFile]) -> Result<Vec<Factory>, ConfigError> {
    if factory_files.is_empty() {
        return Err(ConfigError::NoFactories);
    }
    let factories = factory_files
        .iter()
        .map(validate_factory)
        .collect::<Result<Vec<_>, _>>()?;
    refuse_shared_names(&factories)?;
    refuse_shared_zones(&factories)?;
    Ok(factories)
}

fn validate_factory(factory_file: &FactoryFile) -> Result<Factory, ConfigError> {
    let factory_name = factory_file.name.trim();
    if factory_name.is_empty() {
        return Err(ConfigError::FactoryWithoutName {
            zone_name: factory_file.zone.clone(),
        });
    }
    let zone =
        Zone::from_name(factory_file.zone.trim()).ok_or_else(|| ConfigError::InvalidZone {
            factory_name: factory_name.to_string(),
            zone_name: factory_file.zone.clone(),
        })?;
    Ok(Factory {
        name: factory_name.to_string(),
        zone,
    })
}

/// `Main` and `main` count as one name: nobody would tell the two factories apart.
fn refuse_shared_names(factories: &[Factory]) -> Result<(), ConfigError> {
    let mut factory_by_lowercase_name: HashMap<String, &Factory> = HashMap::new();
    for factory in factories {
        if let Some(earlier_factory) =
            factory_by_lowercase_name.insert(factory.name.to_lowercase(), factory)
        {
            return Err(ConfigError::DuplicateFactoryName {
                first_factory_name: earlier_factory.name.clone(),
                second_factory_name: factory.name.clone(),
            });
        }
    }
    Ok(())
}

fn refuse_shared_zones(factories: &[Factory]) -> Result<(), ConfigError> {
    let mut factory_by_zone: HashMap<Zone, &Factory> = HashMap::new();
    for factory in factories {
        if let Some(earlier_factory) = factory_by_zone.insert(factory.zone, factory) {
            return Err(ConfigError::SharedZone {
                zone: factory.zone,
                first_factory_name: earlier_factory.name.clone(),
                second_factory_name: factory.name.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A factory in the zone A1.
    fn factory_file(factory_name: &str) -> FactoryFile {
        FactoryFile {
            name: factory_name.to_string(),
            zone: "A1".to_string(),
        }
    }

    impl FactoryFile {
        fn in_zone(self, zone_name: &str) -> Self {
            Self {
                zone: zone_name.to_string(),
                ..self
            }
        }
    }

    #[test]
    fn the_factories_keep_the_order_of_the_file() {
        let factory_files = [factory_file("Main").in_zone("B1"), factory_file("From us")];
        let factory_names: Vec<String> = validate_factories(&factory_files)
            .unwrap()
            .into_iter()
            .map(|factory| factory.name)
            .collect();
        assert_eq!(factory_names, ["Main", "From us"]);
    }

    #[test]
    fn a_factory_stands_in_the_zone_it_names() {
        let factories = validate_factories(&[factory_file("Main").in_zone("C2")]).unwrap();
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
        let factories = validate_factories(&[factory_file(" Main ")]).unwrap();
        assert_eq!(factories[0].name, "Main");
    }

    #[test]
    fn a_floor_without_a_factory_is_rejected() {
        let config_error = validate_factories(&[]).unwrap_err();
        assert!(matches!(config_error, ConfigError::NoFactories));
    }

    #[test]
    fn a_factory_with_a_blank_name_is_rejected_naming_its_zone() {
        let config_error = validate_factories(&[factory_file(" ").in_zone("B3")]).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::FactoryWithoutName { .. }
        ));
        assert!(config_error.to_string().contains("`B3`"));
    }

    #[test]
    fn two_factories_of_the_same_name_are_rejected() {
        let factory_files = [factory_file("Main"), factory_file("Main").in_zone("B1")];
        let config_error = validate_factories(&factory_files).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::DuplicateFactoryName { .. }
        ));
    }

    #[test]
    fn factory_names_differing_only_by_capitals_or_spaces_around_them_are_the_same_name() {
        let factory_files = [
            factory_file("From us"),
            factory_file(" from US ").in_zone("B1"),
        ];
        let error_message = validate_factories(&factory_files).unwrap_err().to_string();
        assert!(error_message.contains("`From us`") && error_message.contains("`from US`"));
    }

    #[test]
    fn a_zone_that_is_not_letters_then_a_number_is_rejected_naming_the_factory() {
        let config_error = validate_factories(&[factory_file("Main").in_zone("1A")]).unwrap_err();
        assert!(matches!(config_error, ConfigError::InvalidZone { .. }));
        let error_message = config_error.to_string();
        assert!(error_message.contains("`Main`") && error_message.contains("`1A`"));
    }

    #[test]
    fn two_factories_in_one_zone_are_rejected_naming_both() {
        let factory_files = [
            factory_file("Main").in_zone("B2"),
            factory_file("From us").in_zone("b2"),
        ];
        let config_error = validate_factories(&factory_files).unwrap_err();
        assert!(matches!(config_error, ConfigError::SharedZone { .. }));
        let error_message = config_error.to_string();
        assert!(error_message.contains("`Main`") && error_message.contains("`From us`"));
    }
}
