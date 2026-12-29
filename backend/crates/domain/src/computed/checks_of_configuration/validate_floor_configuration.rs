use crate::aggregates::floor_configuration::check::Check;
use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use crate::computed::floor_plan::FloorPlan;
use crate::computed::floor_plan::factory_plan::FactoryPlan;
use crate::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use crate::computed::floor_plan::line_plan::LinePlan;

use crate::aggregates::floor_configuration::FloorConfiguration;
use crate::aggregates::floor_configuration::line::Line;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::validate_checks::{
    validate_check_scopes, validate_checks,
};
use crate::computed::checks_of_configuration::validate_clients::{
    validate_clients, validate_line_clients,
};
use crate::computed::checks_of_configuration::validate_drawing_limits::validate_drawing_limits;
use crate::computed::checks_of_configuration::validate_factories::validate_factories;
use crate::computed::checks_of_configuration::validate_feature_source::validate_feature_source;
use crate::computed::checks_of_configuration::validate_feeds::validate_feeds;
use crate::computed::checks_of_configuration::validate_gitlab_scope::validate_gitlab_scope;
use crate::computed::checks_of_configuration::validate_line::validate_line;
use crate::computed::checks_of_configuration::validate_line_factories::validate_line_factories;
use crate::computed::checks_of_configuration::validate_main_label_priority::validate_main_label_priority;
use crate::computed::checks_of_configuration::validate_main_labels::validate_main_labels;
use crate::computed::checks_of_configuration::validate_ore::validate_ore;
use crate::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};

/// Runs every check on a floor configuration and makes the floor plan of it. The faults come in two rounds:
/// first those of each part alone; once every part is sound, those between parts (two lines that could take the same work
/// item, a line feeding one that does not exist), which cannot be told from a part that is itself faulty.
pub fn validate_floor_configuration(
    floor_configuration: &FloorConfiguration,
) -> Validated<FloorPlan> {
    let floor_plan_without_ore: FloorPlan = validate_each_part(floor_configuration)?;
    let ore_factory_name: Option<String> = validate_between_parts(
        &floor_plan_without_ore,
        floor_configuration.ore_factory_name.as_deref(),
    )?;
    Ok(FloorPlan {
        ore_factory_name,
        ..floor_plan_without_ore
    })
}

/// The first round: each part on its own. The ore is left out, since it is checked against the factories.
fn validate_each_part(floor_configuration: &FloorConfiguration) -> Validated<FloorPlan> {
    let gitlab: Validated<GitlabScope> = validate_gitlab_scope(&floor_configuration.gitlab);
    let feature_source: Validated<FeatureSourcePlan> =
        validate_feature_source(&floor_configuration.feature_source);
    let factories: Validated<Vec<FactoryPlan>> = validate_factories(&floor_configuration.factories);
    let lines: Validated<Vec<LinePlan>> = validate_lines(&floor_configuration.lines);
    let clients: Validated<Vec<Client>> = validate_clients(&floor_configuration.clients);
    let checks: Validated<Vec<Check>> = validate_checks(&floor_configuration.checks);
    sound_unless(
        [
            faults_of(&gitlab),
            faults_of(&feature_source),
            faults_of(&factories),
            faults_of(&lines),
            faults_of(&clients),
            faults_of(&checks),
        ]
        .concat(),
    )?;
    Ok(FloorPlan {
        gitlab: gitlab?,
        feature_source: feature_source?,
        factories: factories?,
        lines: lines?,
        main_label_priority: floor_configuration.main_label_priority.clone(),
        checks: checks?,
        ore_factory_name: None,
        clients: clients?,
    })
}

/// The lines in the order written, each checked on its own.
fn validate_lines(lines: &[Line]) -> Validated<Vec<LinePlan>> {
    if lines.is_empty() {
        let lines_place: ConfigurationPlace = ConfigurationPlace::section("lines");
        return Err(vec![ConfigurationFault::NoLines.at(lines_place)]);
    }
    all_sound(lines.iter().map(validate_line))
}

/// The checks that compare parts with each other. Returns the name of the factory the ore lies in, `None` without ore.
fn validate_between_parts(
    floor_plan: &FloorPlan,
    ore_factory_name: Option<&str>,
) -> Validated<Option<String>> {
    let FloorPlan {
        factories,
        lines,
        main_label_priority,
        checks,
        clients,
        ..
    }: &FloorPlan = floor_plan;
    let ore_factory_name: Validated<Option<String>> = validate_ore(ore_factory_name, factories);
    sound_unless(
        [
            faults_of(&validate_line_clients(lines, clients)),
            faults_of(&validate_main_labels(lines)),
            faults_of(&validate_main_label_priority(main_label_priority, lines)),
            faults_of(&validate_feeds(lines)),
            faults_of(&validate_line_factories(lines, factories)),
            faults_of(&validate_drawing_limits(lines, factories)),
            faults_of(&ore_factory_name),
            faults_of(&validate_check_scopes(checks, lines)),
        ]
        .concat(),
    )?;
    ore_factory_name
}
