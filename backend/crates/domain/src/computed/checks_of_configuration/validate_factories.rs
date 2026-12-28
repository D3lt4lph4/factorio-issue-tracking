use std::collections::HashMap;

use crate::aggregates::floor_configuration::factory_flow::FactoryFlow;
use crate::computed::floor_plan::factory_plan::FactoryPlan;
use crate::computed::floor_plan::zone::Zone;

use crate::aggregates::floor_configuration::written_floor_configuration::WrittenFactory;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};

/// The factories in the order written. The name of a factory is its key, and it stands alone in its zone.
pub fn validate_factories(written_factories: &[WrittenFactory]) -> Validated<Vec<FactoryPlan>> {
    if written_factories.is_empty() {
        let factories_place: ConfigurationPlace = ConfigurationPlace::section("factories");
        return Err(vec![ConfigurationFault::NoFactories.at(factories_place)]);
    }
    let factories: Vec<FactoryPlan> = all_sound(written_factories.iter().enumerate().map(
        |(factory_index, written_factory): (usize, &WrittenFactory)| {
            validate_factory(factory_index, written_factory)
        },
    ))?;
    sound_unless([shared_names(&factories), shared_zones(&factories)].concat())?;
    Ok(factories)
}

fn validate_factory(
    factory_index: usize,
    written_factory: &WrittenFactory,
) -> Validated<FactoryPlan> {
    let name: Validated<String> = validated_name(factory_index, written_factory);
    let zone: Validated<Zone> = validated_zone(factory_index, written_factory);
    let flows: Validated<FactoryFlow> = validated_flow(factory_index, written_factory);
    sound_unless([faults_of(&name), faults_of(&zone), faults_of(&flows)].concat())?;
    Ok(FactoryPlan {
        name: name?,
        zone: zone?,
        flows: flows?,
    })
}

fn validated_name(factory_index: usize, written_factory: &WrittenFactory) -> Validated<String> {
    let factory_name: &str = written_factory.name.trim();
    if factory_name.is_empty() {
        return Err(vec![
            ConfigurationFault::FactoryWithoutName {
                zone_name: written_factory.zone.clone(),
            }
            .at(factory_place(factory_index).key("name")),
        ]);
    }
    Ok(factory_name.to_string())
}

fn validated_zone(factory_index: usize, written_factory: &WrittenFactory) -> Validated<Zone> {
    Zone::from_name(written_factory.zone.trim()).ok_or_else(|| {
        vec![
            ConfigurationFault::InvalidZone {
                factory_name: written_factory.name.trim().to_string(),
                zone_name: written_factory.zone.clone(),
            }
            .at(factory_place(factory_index).key("zone")),
        ]
    })
}

fn validated_flow(
    factory_index: usize,
    written_factory: &WrittenFactory,
) -> Validated<FactoryFlow> {
    match written_factory.flows.as_deref() {
        None | Some("right") => Ok(FactoryFlow::Right),
        Some("down") => Ok(FactoryFlow::Down),
        Some("up") => Ok(FactoryFlow::Up),
        Some(unknown_flow) => Err(vec![
            ConfigurationFault::UnknownFlow {
                factory_name: written_factory.name.trim().to_string(),
                flow: unknown_flow.to_string(),
            }
            .at(factory_place(factory_index).key("flows")),
        ]),
    }
}

/// `Main` and `main` count as one name: nobody would tell the two factories apart.
fn shared_names(factories: &[FactoryPlan]) -> Vec<PlacedFault> {
    let mut factory_by_lowercase_name: HashMap<String, &FactoryPlan> = HashMap::new();
    let mut placed_faults: Vec<PlacedFault> = vec![];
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

fn shared_zones(factories: &[FactoryPlan]) -> Vec<PlacedFault> {
    let mut factory_by_zone: HashMap<Zone, &FactoryPlan> = HashMap::new();
    let mut placed_faults: Vec<PlacedFault> = vec![];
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
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// A factory in the zone A1.
    fn written_factory(factory_name: &str) -> WrittenFactory {
        WrittenFactory {
            name: factory_name.to_string(),
            zone: "A1".to_string(),
            flows: None,
        }
    }

    impl WrittenFactory {
        fn in_zone(self, zone_name: &str) -> Self {
            Self {
                zone: zone_name.to_string(),
                ..self
            }
        }

        fn flowing(self, flow: &str) -> Self {
            Self {
                flows: Some(flow.to_string()),
                ..self
            }
        }
    }

    #[test]
    fn the_factories_keep_the_order_of_the_file() {
        let written_factories: [WrittenFactory; 2] = [
            written_factory("Main").in_zone("B1"),
            written_factory("From us"),
        ];
        let factory_names: Vec<String> = validate_factories(&written_factories)
            .unwrap()
            .into_iter()
            .map(|factory: FactoryPlan| factory.name)
            .collect();
        assert_eq!(factory_names, ["Main", "From us"]);
    }

    #[test]
    fn a_factory_stands_in_the_zone_it_names() {
        let factories: Vec<FactoryPlan> =
            validate_factories(&[written_factory("Main").in_zone("C2")]).unwrap();
        assert_eq!(
            factories[0].zone,
            Zone {
                column_number: 3,
                row_number: 2
            }
        );
    }

    #[test]
    fn a_factory_saying_nothing_of_its_direction_is_one_of_rows() {
        let factories: Vec<FactoryPlan> = validate_factories(&[written_factory("Main")]).unwrap();
        assert_eq!(factories[0].flows, FactoryFlow::Right);
    }

    #[test]
    fn a_factory_flows_the_way_it_says() {
        for (flow, factory_flow) in [
            ("right", FactoryFlow::Right),
            ("down", FactoryFlow::Down),
            ("up", FactoryFlow::Up),
        ] {
            let factories: Vec<FactoryPlan> =
                validate_factories(&[written_factory("Main").flowing(flow)]).unwrap();
            assert_eq!(factories[0].flows, factory_flow, "{flow}");
        }
    }

    #[test]
    fn an_unknown_direction_is_refused_at_the_direction() {
        let placed_fault: PlacedFault =
            validate_factories(&[written_factory("Main").flowing("sideways")]).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::UnknownFlow { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "factories[0].flows"
        );
    }

    #[test]
    fn the_spaces_around_the_name_of_a_factory_are_dropped() {
        let factories: Vec<FactoryPlan> = validate_factories(&[written_factory(" Main ")]).unwrap();
        assert_eq!(factories[0].name, "Main");
    }

    #[test]
    fn a_floor_without_a_factory_is_rejected() {
        let configuration_fault: ConfigurationFault = validate_factories(&[]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::NoFactories
        ));
    }

    #[test]
    fn a_factory_with_a_blank_name_is_rejected_naming_its_zone() {
        let configuration_fault: ConfigurationFault =
            validate_factories(&[written_factory(" ").in_zone("B3")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FactoryWithoutName { .. }
        ));
        assert!(configuration_fault.to_string().contains("`B3`"));
    }

    #[test]
    fn two_factories_of_the_same_name_are_rejected() {
        let written_factories: [WrittenFactory; 2] = [
            written_factory("Main"),
            written_factory("Main").in_zone("B1"),
        ];
        let configuration_fault: ConfigurationFault =
            validate_factories(&written_factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateFactoryName { .. }
        ));
    }

    #[test]
    fn factory_names_differing_only_by_capitals_or_spaces_around_them_are_the_same_name() {
        let written_factories: [WrittenFactory; 2] = [
            written_factory("From us"),
            written_factory(" from US ").in_zone("B1"),
        ];
        let fault_message: String = validate_factories(&written_factories)
            .only_fault()
            .to_string();
        assert!(fault_message.contains("`From us`") && fault_message.contains("`from US`"));
    }

    #[test]
    fn a_zone_that_is_not_letters_then_a_number_is_rejected_naming_the_factory() {
        let configuration_fault: ConfigurationFault =
            validate_factories(&[written_factory("Main").in_zone("1A")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::InvalidZone { .. }
        ));
        let fault_message: String = configuration_fault.to_string();
        assert!(fault_message.contains("`Main`") && fault_message.contains("`1A`"));
    }

    #[test]
    fn two_factories_in_one_zone_are_rejected_naming_both() {
        let written_factories: [WrittenFactory; 2] = [
            written_factory("Main").in_zone("B2"),
            written_factory("From us").in_zone("B2"),
        ];
        let configuration_fault: ConfigurationFault =
            validate_factories(&written_factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::SharedZone { .. }
        ));
        let fault_message: String = configuration_fault.to_string();
        assert!(fault_message.contains("`Main`") && fault_message.contains("`From us`"));
    }

    #[test]
    fn a_zone_written_in_small_letters_is_the_same_zone_as_in_capitals() {
        let written_factories: [WrittenFactory; 2] = [
            written_factory("Main").in_zone("B2"),
            written_factory("From us").in_zone("b2"),
        ];
        let configuration_fault: ConfigurationFault =
            validate_factories(&written_factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::SharedZone { .. }
        ));
    }
}
