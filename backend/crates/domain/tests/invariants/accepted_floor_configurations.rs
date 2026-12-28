use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::checks_of_configuration::validated::Validated;
use factory_domain::computed::floor_plan::FloorConfiguration;

/// Checks an invariant on every floor configuration that the real checks accept, and prints on how many (shown by
/// `cargo test -- --nocapture`). `check_invariant` panics on a counterexample and returns how many cases it checked.
/// Fails when no configuration is accepted or no case checked: the invariant would then hold of nothing. Fails too when
/// none is refused: the configurations would then hold nothing for the checks to keep out.
pub fn check_on_accepted_floor_configurations(
    invariant: &str,
    written_floor_configurations: impl Iterator<Item = WrittenFloorConfiguration>,
    check_invariant: impl Fn(&FloorConfiguration) -> usize,
) {
    let mut enumerated_configuration_count: usize = 0;
    let mut accepted_configuration_count: usize = 0;
    let mut checked_case_count: usize = 0;
    for written_floor_configuration in written_floor_configurations {
        enumerated_configuration_count += 1;
        let validated_floor_configuration: Validated<FloorConfiguration> =
            validate_floor_configuration(&written_floor_configuration);
        if let Ok(floor_configuration) = validated_floor_configuration {
            accepted_configuration_count += 1;
            checked_case_count += check_invariant(&floor_configuration);
        }
    }
    let refused_configuration_count: usize =
        enumerated_configuration_count - accepted_configuration_count;
    println!(
        "{invariant}: {enumerated_configuration_count} configurations enumerated, {accepted_configuration_count} accepted, {refused_configuration_count} refused, {checked_case_count} cases checked"
    );
    assert!(
        accepted_configuration_count > 0,
        "no configuration was accepted"
    );
    assert!(
        refused_configuration_count > 0,
        "no configuration was refused"
    );
    assert!(checked_case_count > 0, "no case was checked");
}
