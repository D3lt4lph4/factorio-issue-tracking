use std::collections::HashMap;

use crate::computed::floor_plan::factory_plan::FactoryPlan;
use crate::computed::floor_plan::zone::Zone;

use crate::aggregates::floor_configuration::factory::Factory;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};

/// The factories in the order written. The name of a factory is its key, and it stands alone in its zone.
pub fn validate_factories(factories: &[Factory]) -> Validated<Vec<FactoryPlan>> {
    if factories.is_empty() {
        let factories_place: ConfigurationPlace = ConfigurationPlace::section("factories");
        return Err(vec![ConfigurationFault::NoFactories.at(factories_place)]);
    }
    let factory_plans: Vec<FactoryPlan> = all_sound(factories.iter().enumerate().map(
        |(factory_index, factory): (usize, &Factory)| validate_factory(factory_index, factory),
    ))?;
    sound_unless([shared_names(&factory_plans), shared_zones(&factory_plans)].concat())?;
    Ok(factory_plans)
}

fn validate_factory(factory_index: usize, factory: &Factory) -> Validated<FactoryPlan> {
    let name: Validated<String> = validated_name(factory_index, factory);
    let zone: Validated<Zone> = validated_zone(factory_index, factory);
    sound_unless([faults_of(&name), faults_of(&zone)].concat())?;
    Ok(FactoryPlan {
        name: name?,
        zone: zone?,
        flows: factory.flows.unwrap_or_default(),
    })
}

fn validated_name(factory_index: usize, factory: &Factory) -> Validated<String> {
    let factory_name: &str = factory.name.trim();
    if factory_name.is_empty() {
        return Err(vec![
            ConfigurationFault::FactoryWithoutName {
                zone_name: factory.zone.clone(),
            }
            .at(factory_place(factory_index).key("name")),
        ]);
    }
    Ok(factory_name.to_string())
}

fn validated_zone(factory_index: usize, factory: &Factory) -> Validated<Zone> {
    Zone::from_name(factory.zone.trim()).ok_or_else(|| {
        vec![
            ConfigurationFault::InvalidZone {
                factory_name: factory.name.trim().to_string(),
                zone_name: factory.zone.clone(),
            }
            .at(factory_place(factory_index).key("zone")),
        ]
    })
}

/// `Main` and `main` count as one name: nobody would tell the two factories apart.
fn shared_names(factory_plans: &[FactoryPlan]) -> Vec<PlacedFault> {
    let mut factory_plan_by_lowercase_name: HashMap<String, &FactoryPlan> = HashMap::new();
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for (factory_index, factory_plan) in factory_plans.iter().enumerate() {
        if let Some(earlier_factory_plan) =
            factory_plan_by_lowercase_name.insert(factory_plan.name.to_lowercase(), factory_plan)
        {
            placed_faults.push(
                ConfigurationFault::DuplicateFactoryName {
                    first_factory_name: earlier_factory_plan.name.clone(),
                    second_factory_name: factory_plan.name.clone(),
                }
                .at(factory_place(factory_index).key("name")),
            );
        }
    }
    placed_faults
}

fn shared_zones(factory_plans: &[FactoryPlan]) -> Vec<PlacedFault> {
    let mut factory_plan_by_zone: HashMap<Zone, &FactoryPlan> = HashMap::new();
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for (factory_index, factory_plan) in factory_plans.iter().enumerate() {
        if let Some(earlier_factory_plan) =
            factory_plan_by_zone.insert(factory_plan.zone, factory_plan)
        {
            placed_faults.push(
                ConfigurationFault::SharedZone {
                    zone: factory_plan.zone,
                    first_factory_name: earlier_factory_plan.name.clone(),
                    second_factory_name: factory_plan.name.clone(),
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
    use crate::aggregates::floor_configuration::factory_flow::FactoryFlow;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// A factory in the zone A1.
    fn factory(factory_name: &str) -> Factory {
        Factory {
            name: factory_name.to_string(),
            zone: "A1".to_string(),
            flows: None,
        }
    }

    impl Factory {
        fn in_zone(self, zone_name: &str) -> Self {
            Self {
                zone: zone_name.to_string(),
                ..self
            }
        }

        fn flowing(self, factory_flow: FactoryFlow) -> Self {
            Self {
                flows: Some(factory_flow),
                ..self
            }
        }
    }

    #[test]
    fn the_factories_keep_the_order_of_the_file() {
        let factories: [Factory; 2] = [factory("Main").in_zone("B1"), factory("From us")];
        let factory_names: Vec<String> = validate_factories(&factories)
            .unwrap()
            .into_iter()
            .map(|factory_plan: FactoryPlan| factory_plan.name)
            .collect();
        assert_eq!(factory_names, ["Main", "From us"]);
    }

    #[test]
    fn a_factory_stands_in_the_zone_it_names() {
        let factory_plans: Vec<FactoryPlan> =
            validate_factories(&[factory("Main").in_zone("C2")]).unwrap();
        assert_eq!(
            factory_plans[0].zone,
            Zone {
                column_number: 3,
                row_number: 2
            }
        );
    }

    #[test]
    fn a_factory_saying_nothing_of_its_direction_is_one_of_rows() {
        let factory_plans: Vec<FactoryPlan> = validate_factories(&[factory("Main")]).unwrap();
        assert_eq!(factory_plans[0].flows, FactoryFlow::Right);
    }

    #[test]
    fn a_factory_flows_the_way_it_says() {
        for factory_flow in [FactoryFlow::Right, FactoryFlow::Down, FactoryFlow::Up] {
            let factory_plans: Vec<FactoryPlan> =
                validate_factories(&[factory("Main").flowing(factory_flow)]).unwrap();
            assert_eq!(factory_plans[0].flows, factory_flow);
        }
    }

    #[test]
    fn the_spaces_around_the_name_of_a_factory_are_dropped() {
        let factory_plans: Vec<FactoryPlan> = validate_factories(&[factory(" Main ")]).unwrap();
        assert_eq!(factory_plans[0].name, "Main");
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
            validate_factories(&[factory(" ").in_zone("B3")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FactoryWithoutName { .. }
        ));
        assert!(configuration_fault.to_string().contains("`B3`"));
    }

    #[test]
    fn two_factories_of_the_same_name_are_rejected() {
        let factories: [Factory; 2] = [factory("Main"), factory("Main").in_zone("B1")];
        let configuration_fault: ConfigurationFault = validate_factories(&factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateFactoryName { .. }
        ));
    }

    #[test]
    fn factory_names_differing_only_by_capitals_or_spaces_around_them_are_the_same_name() {
        let factories: [Factory; 2] = [factory("From us"), factory(" from US ").in_zone("B1")];
        let fault_message: String = validate_factories(&factories).only_fault().to_string();
        assert!(fault_message.contains("`From us`") && fault_message.contains("`from US`"));
    }

    #[test]
    fn a_zone_that_is_not_letters_then_a_number_is_rejected_naming_the_factory() {
        let configuration_fault: ConfigurationFault =
            validate_factories(&[factory("Main").in_zone("1A")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::InvalidZone { .. }
        ));
        let fault_message: String = configuration_fault.to_string();
        assert!(fault_message.contains("`Main`") && fault_message.contains("`1A`"));
    }

    #[test]
    fn two_factories_in_one_zone_are_rejected_naming_both() {
        let factories: [Factory; 2] = [
            factory("Main").in_zone("B2"),
            factory("From us").in_zone("B2"),
        ];
        let configuration_fault: ConfigurationFault = validate_factories(&factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::SharedZone { .. }
        ));
        let fault_message: String = configuration_fault.to_string();
        assert!(fault_message.contains("`Main`") && fault_message.contains("`From us`"));
    }

    #[test]
    fn a_zone_written_in_small_letters_is_the_same_zone_as_in_capitals() {
        let factories: [Factory; 2] = [
            factory("Main").in_zone("B2"),
            factory("From us").in_zone("b2"),
        ];
        let configuration_fault: ConfigurationFault = validate_factories(&factories).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::SharedZone { .. }
        ));
    }
}
