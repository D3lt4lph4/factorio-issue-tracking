use factory_domain::factory::Factory;
use factory_domain::line::{Line, LineDestination, Shipping};

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, sound_unless};

/// What a line may not be because of the way the lines of its factory run: limits of what the floor can draw, not rules
/// of the process.
pub fn validate_drawing_limits(lines: &[Line], factories: &[Factory]) -> Validated<()> {
    let placed_faults = factories
        .iter()
        .flat_map(|factory| {
            let lines_of_factory: Vec<&Line> = lines
                .iter()
                .filter(|line| line.factory_name == factory.name)
                .collect();
            if factory.has_columns() {
                [
                    fed_columns(factory, &lines_of_factory),
                    rocket_columns(factory, &lines_of_factory),
                ]
            } else {
                [
                    train_lines_in_rows(factory, &lines_of_factory),
                    groups_in_rows(factory, &lines_of_factory),
                ]
            }
        })
        .flatten()
        .collect();
    sound_unless(placed_faults)
}

/// The tracks of a factory of rows cross its yard, not the ends of its lines.
fn train_lines_in_rows(factory: &Factory, lines_of_factory: &[&Line]) -> Vec<PlacedFault> {
    lines_of_factory
        .iter()
        .filter(|line| line.ships_by == Shipping::Train)
        .map(|line| {
            ConfigurationFault::TrainLineInFactoryOfRows {
                line_key: line.key.clone(),
                factory_name: factory.name.clone(),
            }
            .at(ConfigurationPlace::line(&line.key).key("ships_by"))
        })
        .collect()
}

/// A group is a frame around columns.
fn groups_in_rows(factory: &Factory, lines_of_factory: &[&Line]) -> Vec<PlacedFault> {
    lines_of_factory
        .iter()
        .filter(|line| line.group.is_some())
        .map(|line| {
            ConfigurationFault::GroupInFactoryOfRows {
                line_key: line.key.clone(),
                factory_name: factory.name.clone(),
            }
            .at(ConfigurationPlace::line(&line.key).key("group"))
        })
        .collect()
}

/// Each fault is at the feeding line. A line feeding one of another factory is refused for that alone.
fn fed_columns(factory: &Factory, lines_of_factory: &[&Line]) -> Vec<PlacedFault> {
    lines_of_factory
        .iter()
        .filter_map(|feeder_line| {
            let LineDestination::Feeds {
                line: target_line_key,
            } = &feeder_line.destination
            else {
                return None;
            };
            lines_of_factory
                .iter()
                .find(|line| &line.key == target_line_key)?;
            Some(
                ConfigurationFault::ColumnIsFed {
                    line_key: target_line_key.clone(),
                    factory_name: factory.name.clone(),
                    feeder_line_key: feeder_line.key.clone(),
                }
                .at(ConfigurationPlace::line(&feeder_line.key).key("feeds")),
            )
        })
        .collect()
}

/// Not a limit that stays: the floor is to draw them. A line that feeds another is refused for that alone.
fn rocket_columns(factory: &Factory, lines_of_factory: &[&Line]) -> Vec<PlacedFault> {
    lines_of_factory
        .iter()
        .filter(|line| {
            line.ships_by == Shipping::Rocket
                && matches!(line.destination, LineDestination::EndsAt { .. })
        })
        .map(|line| {
            ConfigurationFault::RocketColumnNotDrawnYet {
                line_key: line.key.clone(),
                factory_name: factory.name.clone(),
            }
            .at(ConfigurationPlace::line(&line.key).key("ships_by"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use factory_domain::factory_flow::FactoryFlow;

    use super::*;
    use crate::test_factory::{FactoryBuilder, factory};
    use crate::test_line::{LineBuilder, line};
    use crate::test_refused_configuration::RefusedConfiguration;

    fn validated_in_columns(lines: &[Line]) -> Validated<()> {
        validate_drawing_limits(lines, &[factory("Main").flowing(FactoryFlow::Down)])
    }

    fn validated_in_rows(lines: &[Line]) -> Validated<()> {
        validate_drawing_limits(lines, &[factory("Main")])
    }

    #[test]
    fn train_lines_stand_in_factories_flowing_down_or_up() {
        let lines = [
            line("support")
                .in_factory("From clients")
                .shipping_by_train(),
            line("audits").in_factory("From us").shipping_by_train(),
        ];
        let factories = [
            factory("From clients").flowing(FactoryFlow::Up),
            factory("From us").flowing(FactoryFlow::Down),
        ];
        assert!(validate_drawing_limits(&lines, &factories).is_ok());
    }

    #[test]
    fn a_train_line_in_a_factory_of_rows_is_refused_at_its_vehicle() {
        let lines = [line("dev"), line("support").shipping_by_train()];
        let placed_fault = validated_in_rows(&lines).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::TrainLineInFactoryOfRows { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.support.ships_by"
        );
    }

    #[test]
    fn the_message_about_a_train_line_in_rows_says_what_to_write_on_the_factory() {
        let lines = [line("support").shipping_by_train()];
        let error_message = validated_in_rows(&lines).only_fault().to_string();
        assert!(
            error_message.contains("`flows: down`") && error_message.contains("`Main`"),
            "{error_message}"
        );
    }

    #[test]
    fn a_group_in_a_factory_of_rows_is_refused_at_the_group() {
        let placed_fault =
            validated_in_rows(&[line("dev").in_group("From us")]).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::GroupInFactoryOfRows { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.dev.group"
        );
    }

    #[test]
    fn a_group_in_a_factory_of_columns_is_accepted() {
        let lines = [line("support").shipping_by_train().in_group("From us")];
        assert!(validated_in_columns(&lines).is_ok());
    }

    #[test]
    fn a_line_feeding_a_column_is_refused_at_what_it_feeds() {
        let lines = [
            line("spec").feeding("support"),
            line("support").shipping_by_train(),
        ];
        let placed_fault = validated_in_columns(&lines).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::ColumnIsFed { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.spec.feeds"
        );
    }

    #[test]
    fn a_rocket_line_in_a_factory_of_columns_is_refused_as_not_drawn_yet() {
        let lines = [line("support").shipping_by_train(), line("urgent")];
        let placed_fault = validated_in_columns(&lines).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::RocketColumnNotDrawnYet { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.urgent.ships_by"
        );
    }
}
