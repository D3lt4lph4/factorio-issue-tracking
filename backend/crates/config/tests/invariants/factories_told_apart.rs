use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::factory_plan::Factory;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_factory_configurations::every_small_factory_configuration;

#[test]
fn no_two_factories_have_the_same_name_or_zone() {
    check_on_accepted_floor_configurations(
        "factories told apart",
        every_small_factory_configuration(),
        assert_factories_told_apart,
    );
}

/// Returns how many pairs of factories were compared.
fn assert_factories_told_apart(floor_configuration: &FloorConfiguration) -> usize {
    let factories: &[Factory] = &floor_configuration.factories;
    let mut compared_pair_count: usize = 0;
    for (factory_index, later_factory) in factories.iter().enumerate() {
        for earlier_factory in &factories[..factory_index] {
            compared_pair_count += 1;
            let have_same_name: bool = is_same_name(&earlier_factory.name, &later_factory.name);
            let stand_in_same_zone: bool = earlier_factory.zone == later_factory.zone;
            assert!(
                !have_same_name && !stand_in_same_zone,
                "two factories have the same name: {have_same_name}, stand in the same zone: {stand_in_same_zone}\n{}",
                readable_floor_configuration(floor_configuration)
            );
        }
    }
    compared_pair_count
}

/// Neither capitals nor the spaces around a name tell two factories apart.
fn is_same_name(factory_name: &str, other_factory_name: &str) -> bool {
    factory_name.trim().to_lowercase() == other_factory_name.trim().to_lowercase()
}
