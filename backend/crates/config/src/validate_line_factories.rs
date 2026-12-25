use factory_domain::factory::Factory;
use factory_domain::line::{Line, LineDestination};

use crate::error::ConfigError;

/// Every line stands in a factory of the list and feeds only a line of the same one, and no factory is left without a
/// line. Every `feeds` must already name an existing line.
pub fn validate_line_factories(lines: &[Line], factories: &[Factory]) -> Result<(), ConfigError> {
    refuse_unknown_factories(lines, factories)?;
    refuse_factories_without_line(lines, factories)?;
    refuse_feeds_between_factories(lines)
}

fn refuse_unknown_factories(lines: &[Line], factories: &[Factory]) -> Result<(), ConfigError> {
    for line in lines {
        if !factories
            .iter()
            .any(|factory| factory.name == line.factory_name)
        {
            return Err(ConfigError::LineInUnknownFactory {
                line_key: line.key.clone(),
                factory_name: line.factory_name.clone(),
            });
        }
    }
    Ok(())
}

/// Nothing would be drawn of such a factory.
fn refuse_factories_without_line(lines: &[Line], factories: &[Factory]) -> Result<(), ConfigError> {
    for factory in factories {
        if !lines.iter().any(|line| line.factory_name == factory.name) {
            return Err(ConfigError::FactoryWithoutLine {
                factory_name: factory.name.clone(),
            });
        }
    }
    Ok(())
}

fn refuse_feeds_between_factories(lines: &[Line]) -> Result<(), ConfigError> {
    for line in lines {
        if let LineDestination::Feeds {
            line: target_line_key,
        } = &line.destination
            && let Some(target_line) = lines.iter().find(|other| &other.key == target_line_key)
            && target_line.factory_name != line.factory_name
        {
            return Err(ConfigError::FeedsAnotherFactory {
                line_key: line.key.clone(),
                factory_name: line.factory_name.clone(),
                target_line_key: target_line.key.clone(),
                target_factory_name: target_line.factory_name.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_factory::factories_named;
    use crate::test_line::{LineBuilder, line};

    #[test]
    fn a_line_feeding_a_line_of_its_own_factory_is_accepted() {
        let lines = [
            line("spec").in_factory("Main").feeding("dev"),
            line("dev").in_factory("Main"),
        ];
        assert!(validate_line_factories(&lines, &factories_named(&["Main"])).is_ok());
    }

    #[test]
    fn a_line_in_a_factory_that_is_not_listed_is_rejected_naming_both() {
        let lines = [
            line("dev").in_factory("Main"),
            line("support").in_factory("Clients"),
        ];
        let config_error =
            validate_line_factories(&lines, &factories_named(&["Main"])).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::LineInUnknownFactory { .. }
        ));
        let error_message = config_error.to_string();
        assert!(error_message.contains("`support`") && error_message.contains("`Clients`"));
    }

    #[test]
    fn a_factory_without_a_line_is_rejected_naming_it() {
        let lines = [line("dev").in_factory("Main")];
        let config_error =
            validate_line_factories(&lines, &factories_named(&["Main", "From us"])).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::FactoryWithoutLine { .. }
        ));
        assert!(config_error.to_string().contains("`From us`"));
    }

    #[test]
    fn a_line_feeding_a_line_of_another_factory_is_rejected_naming_both_factories() {
        let lines = [
            line("spec").in_factory("From us").feeding("dev"),
            line("dev").in_factory("Main"),
        ];
        let config_error =
            validate_line_factories(&lines, &factories_named(&["Main", "From us"])).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::FeedsAnotherFactory { .. }
        ));
        let error_message = config_error.to_string();
        assert!(error_message.contains("`Main`") && error_message.contains("`From us`"));
    }
}
