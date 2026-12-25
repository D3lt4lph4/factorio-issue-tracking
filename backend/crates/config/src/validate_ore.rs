use factory_domain::factory::Factory;
use factory_domain::line::{Line, Shipping};

use crate::error::ConfigError;
use crate::floor_configuration_file::OreFile;

/// The name of the factory the ore lies in; `None` when the file shows no ore.
pub fn validate_ore(
    ore_file: Option<&OreFile>,
    factories: &[Factory],
    lines: &[Line],
) -> Result<Option<String>, ConfigError> {
    let Some(ore_file) = ore_file else {
        return Ok(None);
    };
    let ore_factory_name = ore_file.factory_name.trim();
    if !factories
        .iter()
        .any(|factory| factory.name == ore_factory_name)
    {
        return Err(ConfigError::OreInUnknownFactory {
            factory_name: ore_factory_name.to_string(),
        });
    }
    if lines
        .iter()
        .any(|line| line.factory_name == ore_factory_name && line.ships_by == Shipping::Train)
    {
        return Err(ConfigError::OreInTrainFactory {
            factory_name: ore_factory_name.to_string(),
        });
    }
    Ok(Some(ore_factory_name.to_string()))
}

#[cfg(test)]
mod tests {
    use factory_domain::line::ColumnFlow;

    use super::*;
    use crate::test_factory::factories_named;
    use crate::test_line::{LineBuilder, line};

    /// The ore in that factory, on a floor whose factory `Main` ships by rocket and `From us` by train.
    fn validated_ore_in(factory_name: &str) -> Result<Option<String>, ConfigError> {
        let lines = [
            line("dev").in_factory("Main"),
            line("audits")
                .in_factory("From us")
                .shipping_by_train(ColumnFlow::Down),
        ];
        let ore_file = OreFile {
            factory_name: factory_name.to_string(),
        };
        validate_ore(
            Some(&ore_file),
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
        let config_error = validated_ore_in("Quarry").unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::OreInUnknownFactory { .. }
        ));
        assert!(config_error.to_string().contains("`Quarry`"));
    }

    #[test]
    fn the_ore_in_a_factory_shipping_by_train_is_rejected_naming_it() {
        let config_error = validated_ore_in("From us").unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::OreInTrainFactory { .. }
        ));
        assert!(config_error.to_string().contains("`From us`"));
    }
}
